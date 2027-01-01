use std::{collections::BTreeMap, str::FromStr};

use ai::provider::{
    AnyProviderCredentials, ConfiguredProviders, Provider, ProviderCategory, ProviderCredentials,
    UnconfiguredProviders,
};
use diesel::NullableExpressionMethods;
use diesel::dsl::count_star;
use diesel::prelude::*;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use jiff::tz::TimeZone;
use num_traits::ToPrimitive;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use auth::{
    pwd::{ContentToHash, hash_pwd},
    types::{Email, Password},
};
use repository::{ModelManager, schema};
use secrets::{AppSecrets, EncryptedPayload};
use support::types::nonempty::NonEmptyString;

use crate::{
    Error, Recipe, Result,
    recipe::structs::recipe::{Category, Keyword},
};

/// Represents a user in the system.
#[derive(Clone, Debug, Queryable, Identifiable, Selectable, Serialize)]
#[diesel(table_name = schema::users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub is_remember_me: bool,
    pub is_email_verified: bool,
    pub is_admin: bool,

    pub password_hash: String,
    pub password_salt: Uuid,
    pub token_salt: Uuid,
}

/// A struct representing a user for login purposes.
pub struct UserForLogin<'a> {
    pub id: Uuid,
    pub email: &'a str,
    pub password_hash: &'a str,
    pub password_salt: Uuid,
    pub token_salt: Uuid,
}

/// A struct for creating a new user from client-provided data.
#[derive(Deserialize)]
pub struct UserForCreate {
    pub email: Email,
    pub password_clear: Password,
}

/// A struct for inserting a new user into the database.
#[derive(Insertable)]
#[diesel(table_name = schema::users)]
pub(crate) struct UserForInsert<'a> {
    pub email: &'a str,
    pub password_hash: String,
    pub password_salt: Uuid,
    pub is_admin: bool,
}

/// Represents an entry in the user categories table.
#[derive(Identifiable, Insertable, Selectable, Queryable, Associations, Debug)]
#[diesel(belongs_to(User))]
#[diesel(belongs_to(Category))]
#[diesel(table_name = schema::users_categories)]
#[diesel(primary_key(user_id, category_id))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct UserCategory {
    pub user_id: Uuid,
    pub category_id: i64,
}

/// Represents an entry in the user keywords table.
#[derive(Identifiable, Insertable, Selectable, Queryable, Associations, Debug)]
#[diesel(belongs_to(User))]
#[diesel(belongs_to(Keyword))]
#[diesel(table_name = schema::users_keywords)]
#[diesel(primary_key(user_id, keyword_id))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub(crate) struct UserKeyword {
    pub user_id: Uuid,
    pub keyword_id: i64,
}

/// A struct representing a user with authentication-related data.
pub struct UserForAuth {
    pub id: Uuid,
    pub email: String,
    pub token_salt: Uuid,
    pub is_remember_me: bool,
    pub is_admin: bool,
}

#[derive(Insertable)]
#[diesel(table_name = schema::user_api_keys)]
struct UserApiKeyForInsert<'a> {
    user_id: Uuid,
    provider_id: i64,
    key_version: i16,
    nonce: &'a [u8],
    ciphertext: &'a [u8],
    key_hint: &'a str,
}

#[derive(Insertable)]
#[diesel(table_name = schema::user_api_providers_endpoints)]
struct UserApiEndpointForInsert<'a> {
    user_id: Uuid,
    provider_id: i64,
    endpoint_url: &'a str,
}

#[derive(Queryable)]
struct ProviderRow {
    id: i64,
    name: String,
    key: Option<StoredKey>,
    endpoint_url: Option<String>,
}

#[derive(Queryable)]
struct StoredKey {
    key_hint: String,
    ciphertext: Vec<u8>,
    nonce: Vec<u8>,
    key_version: i16,
}

impl ProviderRow {
    fn encrypted_key(&self) -> Option<EncryptedPayload> {
        let key = self.key.as_ref()?;

        Some(EncryptedPayload {
            ciphertext: key.ciphertext.clone(),
            nonce: key.nonce.clone(),
            key_version: key.key_version.to_u16()?,
            key_hint: key.key_hint.clone(),
        })
    }

    fn credentials(&self) -> Result<Option<AnyProviderCredentials>> {
        let endpoint = self
            .endpoint_url
            .as_deref()
            .map(|url| NonEmptyString::from_str(url).map_err(|_| Error::EmptyInput))
            .transpose()?;

        Ok(match (self.encrypted_key(), endpoint) {
            (None, None) => None,
            (None, Some(endpoint)) => Some(ProviderCredentials::new_endpoint(&endpoint).into()),
            (Some(key), None) => Some(ProviderCredentials::new_api_key(key).into()),
            (Some(key), Some(endpoint)) => {
                Some(ProviderCredentials::new_api_key_and_endpoint(key, &endpoint).into())
            }
        })
    }
}

impl User {
    /// Retrieves all of the users in the database.
    pub async fn all(mm: &ModelManager) -> Result<Vec<Self>> {
        Ok(schema::users::table
            .select(Self::as_select())
            .load::<Self>(&mut mm.pool.get().await?)
            .await?)
    }

    /// Retrieves all of a user's recipe categories.
    pub async fn categories(mm: &ModelManager, user_id: Uuid) -> Result<Vec<Category>> {
        let mut conn = mm.pool.get().await?;

        let user = schema::users::table
            .filter(schema::users::id.eq(user_id))
            .select(Self::as_select())
            .get_result(&mut conn)
            .await?;

        let categories = UserCategory::belonging_to(&user)
            .inner_join(schema::categories::table)
            .select(Category::as_select())
            .order_by(schema::categories::name.asc())
            .load(&mut conn)
            .await?;

        Ok(categories)
    }

    /// Deletes a user from the database.
    pub async fn delete(mm: &ModelManager, user_id: Uuid) -> Result<()> {
        use schema::users::dsl::{id, users};

        let num_deleted = diesel::delete(users.filter(id.eq(user_id)))
            .execute(&mut mm.pool.get().await?)
            .await?;

        match num_deleted {
            0 => Err(Error::EntityNotFound {
                entity: "user",
                id: user_id.to_string(),
            }),
            _ => Ok(()),
        }
    }

    /// Finds a user by their email address.
    pub async fn get_user_by_email(mm: &ModelManager, user_email: &Email) -> Result<Option<Self>> {
        use schema::users::dsl::{email, users};

        let user = users
            .filter(email.eq(user_email.as_ref()))
            .select(Self::as_select())
            .first::<Self>(&mut mm.pool.get().await?)
            .await
            .optional()?;

        Ok(user)
    }

    /// Finds a user by their user ID.
    pub async fn get_user_by_id(mm: &ModelManager, user_id: Uuid) -> Result<Option<Self>> {
        use schema::users::dsl::{id, users};

        let user = users
            .filter(id.eq(user_id))
            .select(Self::as_select())
            .first::<Self>(&mut mm.pool.get().await?)
            .await
            .optional()?;

        Ok(user)
    }

    /// Finds user authentication data by email.
    pub async fn get_user_auth_by_email(
        mm: &ModelManager,
        user_email: &Email,
    ) -> Result<Option<UserForAuth>> {
        match Self::get_user_by_email(mm, user_email).await? {
            Some(user) => Ok(Some(UserForAuth {
                id: user.id,
                email: user.email,
                token_salt: user.token_salt,
                is_remember_me: user.is_remember_me,
                is_admin: user.is_admin,
            })),
            None => Err(Error::EntityNotFound {
                id: "-1".into(),
                entity: "user for auth",
            }),
        }
    }

    /// Finds the first user authentication data by email.
    pub async fn get_first_admin(mm: &ModelManager) -> Result<Option<Self>> {
        let user = schema::users::table
            .filter(schema::users::is_admin.eq(true))
            .select(Self::as_select())
            .order(schema::users::id.asc())
            .first::<Self>(&mut mm.pool.get().await?)
            .await
            .optional()?;

        Ok(user)
    }

    /// Fetches all of the user's favourite recipes.
    pub async fn favourite_recipes(mm: &ModelManager, user_id: Uuid) -> Result<Vec<Recipe>> {
        let recipes = schema::recipes::table
            .filter(schema::recipes::user_id.eq(user_id))
            .filter(schema::recipes::is_favourite.eq(true))
            .select(Recipe::as_select())
            .load::<Recipe>(&mut mm.pool.get().await?)
            .await?;

        Ok(recipes)
    }

    /// Retrieves all of a user's recipe keywords.
    pub async fn keywords(mm: &ModelManager, user_id: Uuid) -> Result<Vec<Keyword>> {
        let mut conn = mm.pool.get().await?;

        let user = schema::users::table
            .filter(schema::users::id.eq(user_id))
            .select(Self::as_select())
            .get_result(&mut conn)
            .await?;

        let keywords = UserKeyword::belonging_to(&user)
            .inner_join(schema::keywords::table)
            .select(Keyword::as_select())
            .load(&mut conn)
            .await?;

        Ok(keywords)
    }

    /// Creates a new user from the provided user creation data.
    pub async fn new(mm: &ModelManager, user_c: UserForCreate) -> Result<Self> {
        let salt = Uuid::new_v4();
        let hash = hash_pwd(ContentToHash {
            content: user_c.password_clear.clone().into_inner(),
            salt,
        })
        .await?;

        Self::new_with_hash(mm, user_c, salt, hash).await
    }

    /// Creates a new user given the password salt and hash.
    ///
    /// The function is hidden as it is only meant to be used in tests for fixtures.
    #[doc(hidden)]
    pub async fn new_with_hash(
        mm: &ModelManager,
        user_c: UserForCreate,
        password_salt: Uuid,
        password_hash: String,
    ) -> Result<Self> {
        use schema::users::dsl::users;

        let user = diesel::insert_into(users)
            .values(&UserForInsert {
                email: user_c.email.as_ref(),
                password_hash,
                password_salt,
                is_admin: Self::all(mm).await?.is_empty(),
            })
            .returning(Self::as_returning())
            .get_result(&mut mm.pool.get().await?)
            .await?;

        Ok(user)
    }

    /// Fetches the number of users in the database.
    pub async fn num_users(mm: &ModelManager) -> Result<i64> {
        let count = schema::users::table
            .select(count_star())
            .first::<i64>(&mut mm.pool.get().await?)
            .await?;

        Ok(count)
    }

    /// Updates the `use_admin_credentials_providers` setting for all users.
    ///
    /// The caller must be the administrator.
    pub async fn update_use_admin_credentials_providers(
        &self,
        mm: &ModelManager,
        use_admin_credentials: bool,
    ) -> Result<()> {
        use schema::user_settings::dsl::{
            provider_credentials_source_user_id, user_id, user_settings,
        };
        use schema::users::dsl as u;

        if !self.is_admin {
            return Err(Error::AdminOnly);
        }

        diesel::update(
            user_settings
                .filter(user_id.ne_all(u::users.filter(u::is_admin.eq(true)).select(u::id))),
        )
        .set(provider_credentials_source_user_id.eq(use_admin_credentials.then_some(self.id)))
        .execute(&mut mm.pool.get().await?)
        .await?;

        Ok(())
    }

    /// Updates the user's preference on whether to bold ingredients in instructions.
    pub async fn update_bold_ingredients(
        &self,
        mm: &ModelManager,
        new_bold_ingredients: bool,
    ) -> Result<()> {
        use schema::user_settings::dsl::{bold_ingredients, user_id, user_settings};

        diesel::update(user_settings.filter(user_id.eq(self.id)))
            .set(bold_ingredients.eq(new_bold_ingredients))
            .execute(&mut mm.pool.get().await?)
            .await?;

        Ok(())
    }

    /// Updates the selected language for the user.
    pub async fn update_language(&self, mm: &ModelManager, new_locale_id: i64) -> Result<String> {
        use schema::user_settings::dsl::{language_id, user_id, user_settings};

        let mut conn = mm.pool.get().await?;

        diesel::update(user_settings.filter(user_id.eq(self.id)))
            .set(language_id.eq(new_locale_id))
            .execute(&mut conn)
            .await?;

        let locale = schema::languages::table
            .filter(schema::languages::id.eq(new_locale_id))
            .select(schema::languages::locale)
            .first::<String>(&mut conn)
            .await?;

        Ok(locale)
    }

    /// Updates the user's paper size.
    pub async fn update_paper_size(&self, mm: &ModelManager, new_paper_size_id: i16) -> Result<()> {
        use schema::user_settings::dsl::{paper_size_id, user_id, user_settings};

        diesel::update(user_settings.filter(user_id.eq(self.id)))
            .set(paper_size_id.eq(new_paper_size_id))
            .execute(&mut mm.pool.get().await?)
            .await?;

        Ok(())
    }

    /// Updates the user's password.
    pub async fn update_password(&self, mm: &ModelManager, password_clear: Password) -> Result<()> {
        use schema::users::dsl::{id, password_hash, users};

        let hashed_password = hash_pwd(ContentToHash {
            content: password_clear.into_inner(),
            salt: self.password_salt,
        })
        .await?;

        diesel::update(users.find(id))
            .set(password_hash.eq(hashed_password))
            .execute(&mut mm.pool.get().await?)
            .await?;

        Ok(())
    }

    /// Updates the user password for the specified user ID.
    pub async fn update_password_by_user_id(
        mm: &ModelManager,
        id: Uuid,
        new_password: Password,
    ) -> Result<()> {
        match Self::get_user_by_id(mm, id).await? {
            Some(user) => user.update_password(mm, new_password).await,
            None => Err(Error::EntityNotFound {
                id: "-1".into(),
                entity: "user for auth",
            }),
        }
    }

    /// Updates the "remember me" flag for the user.
    pub async fn update_remember_me(
        mm: &ModelManager,
        user_id: Uuid,
        new_value: bool,
    ) -> Result<()> {
        use schema::users::dsl::{is_remember_me, users};

        diesel::update(users.find(user_id))
            .set(is_remember_me.eq(new_value))
            .execute(&mut mm.pool.get().await?)
            .await?;

        Ok(())
    }

    /// Updates the user's timezone.
    pub async fn update_timezone(&self, mm: &ModelManager, new_tz: &TimeZone) -> Result<()> {
        use schema::user_settings::dsl::{timezone, user_id, user_settings};

        let name = new_tz.iana_name().unwrap_or("UTC");

        diesel::update(user_settings.filter(user_id.eq(self.id)))
            .set(timezone.eq(name))
            .execute(&mut mm.pool.get().await?)
            .await?;

        Ok(())
    }

    /// Gets the API providers configured and not configured by the user.
    ///
    /// It returns the configured and unconfigured providers belonging to the owner.
    pub async fn api_providers(
        &self,
        mm: &ModelManager,
        provider_category: &ProviderCategory,
    ) -> Result<(Uuid, (ConfiguredProviders, UnconfiguredProviders))> {
        let mut conn = mm.pool.get().await?;

        let owner_id = self.provider_credentials_owner_id(&mut conn).await?;

        let configured = self
            .api_providers_configured(&mut conn, provider_category, owner_id)
            .await?;

        let unconfigured = self
            .api_providers_not_configured(&mut conn, provider_category, owner_id)
            .await?;

        Ok((owner_id, (configured, unconfigured)))
    }

    async fn provider_credentials_owner_id(&self, conn: &mut AsyncPgConnection) -> Result<Uuid> {
        use schema::user_settings::dsl as s;

        let source: Option<Uuid> = s::user_settings
            .filter(s::user_id.eq(self.id))
            .select(s::provider_credentials_source_user_id)
            .first::<Option<Uuid>>(conn)
            .await
            .optional()?
            .flatten();

        Ok(source.unwrap_or(self.id))
    }

    async fn api_providers_configured(
        &self,
        conn: &mut AsyncPgConnection,
        provider_category: &ProviderCategory,
        user_owner_id: Uuid,
    ) -> Result<ConfiguredProviders> {
        use schema::{
            api_provider_category as cat, api_providers as p, user_api_keys as k,
            user_api_providers_endpoints as e,
        };

        let rows: Vec<ProviderRow> = p::table
            .inner_join(cat::table)
            .left_join(k::table.on(k::provider_id.eq(p::id).and(k::user_id.eq(user_owner_id))))
            .left_join(e::table.on(e::provider_id.eq(p::id).and(e::user_id.eq(user_owner_id))))
            .filter(cat::name.eq(provider_category.as_str()))
            .order(p::name)
            .select((
                p::id,
                p::name,
                (k::key_hint, k::ciphertext, k::nonce, k::key_version).nullable(),
                schema::user_api_providers_endpoints::endpoint_url.nullable(),
            ))
            .load(conn)
            .await?;

        let mut map = BTreeMap::new();
        for row in rows {
            if let Some(credentials) = row.credentials()? {
                map.insert(Provider::new(row.id, &row.name), credentials);
            }
        }

        Ok(ConfiguredProviders::new(map))
    }

    async fn api_providers_not_configured(
        &self,
        conn: &mut AsyncPgConnection,
        provider_category: &ProviderCategory,
        user_owner_id: Uuid,
    ) -> Result<UnconfiguredProviders> {
        let rows: Vec<(i64, String)> = schema::api_providers::table
            .inner_join(schema::api_provider_category::table)
            .left_join(
                schema::user_api_keys::table.on(schema::user_api_keys::provider_id
                    .eq(schema::api_providers::id)
                    .and(schema::user_api_keys::user_id.eq(user_owner_id))),
            )
            .left_join(
                schema::user_api_providers_endpoints::table.on(
                    schema::user_api_providers_endpoints::provider_id
                        .eq(schema::api_providers::id)
                        .and(schema::user_api_providers_endpoints::user_id.eq(user_owner_id)),
                ),
            )
            .filter(schema::api_provider_category::name.eq(provider_category.as_str()))
            .filter(
                schema::user_api_keys::id
                    .is_null()
                    .and(schema::user_api_providers_endpoints::id.is_null()),
            )
            .order(schema::api_providers::name)
            .select((schema::api_providers::id, schema::api_providers::name))
            .load(conn)
            .await?;

        Ok(rows
            .into_iter()
            .map(|(id, name)| Provider::new(id, &name))
            .collect())
    }

    /// Encrypts and adds the API key and endpoint of a provider for the user.
    ///
    /// It is basically a convenient function that calls [`configure_api_provider_with_endpoint`]
    /// and [`configure_api_provider_with_key`].
    ///
    /// # Panics
    ///
    /// An unwrap is called when creating a [`NonEmptyString`] from the string "*****".
    /// However, the operation will never fail because the string is not empty.
    pub async fn configure_api_provider_with_key_and_endpoint(
        &self,
        conn: &mut AsyncPgConnection,
        secrets: &AppSecrets,
        provider_id: i64,
        key: &NonEmptyString,
        endpoint: &NonEmptyString,
    ) -> Result<AnyProviderCredentials> {
        let (key, endpoint) = conn
            .transaction::<_, Error, _>(async |conn| {
                let key = self
                    .configure_api_provider_with_key(conn, secrets, provider_id, key)
                    .await?;

                let endpoint = self
                    .configure_api_provider_with_endpoint(conn, provider_id, endpoint)
                    .await?;

                Ok((key, endpoint))
            })
            .await?;

        let AnyProviderCredentials::ApiKeyOnly(mut key) = key else {
            unreachable!("key is always returned");
        };

        let AnyProviderCredentials::EndpointOnly(endpoint) = endpoint else {
            unreachable!("endpoint is always returned");
        };

        let api_key = key.api_key.take().ok_or(Error::EmptyInput)?;

        let endpoint = NonEmptyString::from_str(endpoint.endpoint.as_deref().unwrap_or_default())
            .unwrap_or_else(|_| NonEmptyString::from_str("*****").unwrap());

        Ok(ProviderCredentials::new_api_key_and_endpoint(api_key, &endpoint).into())
    }

    /// Update the API key and endpoint of a provider for the user.
    pub async fn reconfigure_api_provider_with_key_and_endpoint(
        &self,
        mm: &ModelManager,
        secrets: &AppSecrets,
        provider_id: i64,
        key: &NonEmptyString,
        endpoint: &NonEmptyString,
    ) -> Result<AnyProviderCredentials> {
        let mut conn = mm.pool.get().await?;

        let creds = conn
            .transaction::<_, Error, _>(async |conn| {
                self.delete_provider(conn, provider_id).await?;
                let creds = self
                    .configure_api_provider_with_key_and_endpoint(
                        conn,
                        secrets,
                        provider_id,
                        key,
                        endpoint,
                    )
                    .await?;
                Ok(creds)
            })
            .await?;

        Ok(creds)
    }

    /// Encrypts and adds the API key of a provider for the user.
    ///
    /// # Panics
    ///
    /// An unwrap is called when creating a [`NonEmptyString`] from the string "*****".
    /// However, the operation will never fail because the string is not empty.
    pub async fn configure_api_provider_with_key(
        &self,
        conn: &mut AsyncPgConnection,
        secrets: &AppSecrets,
        provider_id: i64,
        key: &NonEmptyString,
    ) -> Result<AnyProviderCredentials> {
        let key = key.as_ref();
        let key_hint = &key[key.len().saturating_sub(4)..];
        let payload = secrets.encrypt_with_master_key(key, key_hint, self.id)?;

        diesel::insert_into(schema::user_api_keys::table)
            .values(UserApiKeyForInsert {
                user_id: self.id,
                provider_id,
                key_version: payload.key_version.to_i16().unwrap_or(1),
                nonce: &payload.nonce,
                ciphertext: &payload.ciphertext,
                key_hint,
            })
            .returning(schema::user_api_keys::key_hint)
            .execute(conn)
            .await?;

        Ok(ProviderCredentials::new_api_key(payload).into())
    }

    /// Updates the API key of a provider for the user.
    pub async fn reconfigure_api_provider_with_key(
        &self,
        mm: &ModelManager,
        secrets: &AppSecrets,
        provider_id: i64,
        key: &NonEmptyString,
    ) -> Result<AnyProviderCredentials> {
        let mut conn = mm.pool.get().await?;

        let creds = conn
            .transaction::<_, Error, _>(async |conn| {
                self.delete_provider(conn, provider_id).await?;
                let creds = self
                    .configure_api_provider_with_key(conn, secrets, provider_id, key)
                    .await?;
                Ok(creds)
            })
            .await?;

        Ok(creds)
    }

    /// Adds the API endpoint of a provider for the user.
    ///
    /// # Panics
    ///
    /// An unwrap is called when creating a [`NonEmptyString`] from the string "*****".
    /// However, the operation will never fail because the string is not empty.
    pub async fn configure_api_provider_with_endpoint(
        &self,
        conn: &mut AsyncPgConnection,
        provider_id: i64,
        endpoint: &NonEmptyString,
    ) -> Result<AnyProviderCredentials> {
        let endpoint: String = diesel::insert_into(schema::user_api_providers_endpoints::table)
            .values(UserApiEndpointForInsert {
                user_id: self.id,
                provider_id,
                endpoint_url: endpoint.as_ref(),
            })
            .returning(schema::user_api_providers_endpoints::endpoint_url)
            .get_result(conn)
            .await?;

        let endpoint = NonEmptyString::from_str(endpoint.as_str())
            .unwrap_or_else(|_| NonEmptyString::from_str("*****").unwrap());
        Ok(ProviderCredentials::new_endpoint(&endpoint).into())
    }

    /// Updates the API endpoint of a provider for the user.
    pub async fn reconfigure_api_provider_with_endpoint(
        &self,
        mm: &ModelManager,
        provider_id: i64,
        endpoint: &NonEmptyString,
    ) -> Result<AnyProviderCredentials> {
        let mut conn = mm.pool.get().await?;

        let creds = conn
            .transaction::<_, Error, _>(async |conn| {
                self.delete_provider(conn, provider_id).await?;
                let creds = self
                    .configure_api_provider_with_endpoint(conn, provider_id, endpoint)
                    .await?;
                Ok(creds)
            })
            .await?;

        Ok(creds)
    }

    /// Deletes the user's configured provider.
    pub async fn delete_provider(
        &self,
        conn: &mut AsyncPgConnection,
        provider_id: i64,
    ) -> Result<()> {
        use schema::user_api_keys as k;
        use schema::user_api_providers_endpoints as p;

        diesel::delete(k::table.filter(k::user_id.eq(self.id).and(k::provider_id.eq(provider_id))))
            .execute(conn)
            .await?;

        diesel::delete(p::table.filter(p::user_id.eq(self.id).and(p::provider_id.eq(provider_id))))
            .execute(conn)
            .await?;

        Ok(())
    }

    /// Fetches the user's configured provider.
    pub async fn fetch_provider(
        &self,
        mm: &ModelManager,
        category: &ProviderCategory,
        provider_id: i64,
    ) -> Result<(Uuid, ConfiguredProviders)> {
        let mut conn = mm.pool.get().await?;

        let owner_id = self.provider_credentials_owner_id(&mut conn).await?;
        let providers = self
            .api_providers_configured(&mut conn, category, owner_id)
            .await?;

        let provider = providers.into_iter().find(|(p, _)| p.id() == provider_id);

        provider.map_or_else(
            || {
                Err(Error::EntityNotFound {
                    entity: "ai provider",
                    id: provider_id.to_string(),
                })
            },
            |c| Ok((owner_id, ConfiguredProviders::new(BTreeMap::from([c])))),
        )
    }
}
