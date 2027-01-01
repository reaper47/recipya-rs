use std::assert_matches;
use std::str::FromStr;

use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use ai::provider::ProviderCategory;
use auth::types::Password;
use models::Recipe;
use models::recipe::structs::recipe::Keyword;
use models::settings::UserSettingDetails;
use models::{recipe::structs::recipe::Category, user::User};
use repository::schema;
use support::types::nonempty::NonEmptyString;
use test_db::default_config;
use test_fixtures::{insert_other_user, insert_user, test_user_email};
use test_harness::{AppState, build_server_logged_in, create_app_state};

use crate::{Result, recipe::utils::a_complete_recipe_for_create};

mod test_all {
    use super::*;

    #[tokio::test]
    async fn test_all_ok() -> Result<()> {
        let state = create_app_state(default_config()).await;
        let user1 = insert_user(&state.mm).await?;
        let user2 = insert_other_user(&state.mm, "slava@ukraini.ua").await?;

        let got = User::all(&state.mm)
            .await?
            .into_iter()
            .map(|u| u.email)
            .collect::<Vec<_>>();

        pretty_assertions::assert_eq!(got, vec![user1.email, user2.email]);
        Ok(())
    }
}

mod api_providers {
    use super::*;

    #[tokio::test]
    async fn test_configure_api_provider_with_key_ok() -> Result<()> {
        let state = create_app_state(default_config()).await;
        let user = insert_user(&state.mm).await?;
        let key = NonEmptyString::from_str(
            "sk-ant-api03-AbCdEfGhIjKlMnOpQrStUvWxYz0123456789_-AbCdEfGhIjKlMnOpQrStUvWxYz0123456789_-AbCdEfGhIjKlMnOpQ-XXXXXXXX",
        )?;
        let (_, (num_before, _)) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;

        user.configure_api_provider_with_key(
            &mut *state.mm.pool.get().await?,
            &state.secrets,
            1,
            &key,
        )
        .await?;

        let (_, (num_after, _)) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;
        assert_eq!(num_after.len(), num_before.len() + 1);
        Ok(())
    }

    #[tokio::test]
    async fn test_configure_api_provider_with_endpoint_ok() -> Result<()> {
        let state = create_app_state(default_config()).await;
        let user = insert_user(&state.mm).await?;
        let endpoint = NonEmptyString::from_str("http://localhost:14432/api")?;
        let (_, (num_before, _)) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;

        user.configure_api_provider_with_endpoint(&mut *state.mm.pool.get().await?, 1, &endpoint)
            .await?;

        let (_, (num_after, _)) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;
        assert_eq!(num_after.len(), num_before.len() + 1);
        Ok(())
    }

    #[tokio::test]
    async fn test_configure_api_provider_with_key_and_endpoint_ok() -> Result<()> {
        let state = create_app_state(default_config()).await;
        let user = insert_user(&state.mm).await?;
        let key = NonEmptyString::from_str(
            "sk-ant-api03-AbCdEfGhIjKlMnOpQrStUvWxYz0123456789_-AbCdEfGhIjKlMnOpQrStUvWxYz0123456789_-AbCdEfGhIjKlMnOpQ-XXXXXXXX",
        )?;
        let endpoint = NonEmptyString::from_str("http://localhost:14432/api")?;
        let (_, (num_before, _)) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;

        user.configure_api_provider_with_key_and_endpoint(
            &mut *state.mm.pool.get().await?,
            &state.secrets,
            1,
            &key,
            &endpoint,
        )
        .await?;

        let (_, (num_after, _)) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;
        assert_eq!(num_after.len(), num_before.len() + 1);
        Ok(())
    }

    #[tokio::test]
    async fn test_delete_user_provider_ok() -> Result<()> {
        let state = create_app_state(default_config()).await;
        let user = insert_user(&state.mm).await?;
        let provider_id = 1;
        let key = NonEmptyString::from_str(
            "sk-ant-api03-AbCdEfGhIjKlMnOpQrStUvWxYz0123456789_-AbCdEfGhIjKlMnOpQrStUvWxYz0123456789_-AbCdEfGhIjKlMnOpQ-XXXXXXXX",
        )?;
        let endpoint = NonEmptyString::from_str("http://localhost:14432/api")?;
        user.configure_api_provider_with_key_and_endpoint(
            &mut *state.mm.pool.get().await?,
            &state.secrets,
            provider_id,
            &key,
            &endpoint,
        )
        .await?;
        let (_, (num_before, _)) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;

        user.delete_provider(&mut *state.mm.pool.get().await?, provider_id)
            .await?;

        let (_, (num_after, _)) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;
        assert_eq!(num_after.len(), num_before.len() - 1);
        Ok(())
    }

    #[tokio::test]
    async fn test_fetch_user_provider_ok() -> Result<()> {
        let state = create_app_state(default_config()).await;
        let user = insert_user(&state.mm).await?;
        let provider_id = 1;
        let key = NonEmptyString::from_str(
            "sk-ant-api03-AbCdEfGhIjKlMnOpQrStUvWxYz0123456789_-AbCdEfGhIjKlMnOpQrStUvWxYz0123456789_-AbCdEfGhIjKlMnOpQ-XXXXXXXX",
        )?;
        user.configure_api_provider_with_key(
            &mut *state.mm.pool.get().await?,
            &state.secrets,
            provider_id,
            &key,
        )
        .await?;

        let (_, got_providers) = user
            .fetch_provider(&state.mm, &ProviderCategory::Ai, provider_id)
            .await?;

        assert_eq!(got_providers.iter().next().unwrap().0.id(), provider_id);
        Ok(())
    }
}

mod test_categories {
    use itertools::Itertools;

    use super::*;

    #[derive(Insertable)]
    #[diesel(table_name = schema::users_categories)]
    struct NewUserCategory {
        user_id: Uuid,
        category_id: i64,
    }

    #[tokio::test]
    async fn test_user_categories_ok() -> Result<()> {
        let (_, state) = build_server_logged_in(default_config()).await?;
        let user_id = User::all(&state.mm).await?[0].id;
        let (id, _name) = diesel::insert_into(schema::categories::table)
            .values(schema::categories::name.eq("date"))
            .get_result::<(i64, String)>(&mut state.mm.pool.get().await?)
            .await?;
        diesel::insert_into(schema::users_categories::table)
            .values(&NewUserCategory {
                category_id: id,
                user_id,
            })
            .execute(&mut state.mm.pool.get().await?)
            .await?;

        let categories = User::categories(&state.mm, user_id).await?;

        let names = [
            "appetizers",
            "bread",
            "breakfasts",
            "condiments",
            "date",
            "dessert",
            "lunch",
            "main dish",
            "salad",
            "side dish",
            "snacks",
            "soups",
            "stews",
            "uncategorized",
        ];
        let want = names
            .iter()
            .map(|name| Category {
                id: categories.iter().find(|c| c.name == *name).unwrap().id,
                name: (*name).into(),
            })
            .collect_vec();
        pretty_assertions::assert_eq!(want, categories);
        Ok(())
    }
}

mod test_count {
    use super::*;

    #[tokio::test]
    async fn test_num_users() -> Result<()> {
        let state = create_app_state(default_config()).await;
        insert_user(&state.mm).await?;
        insert_other_user(&state.mm, "slava@ukraini.ua").await?;

        let num_users = User::num_users(&state.mm).await?;

        pretty_assertions::assert_eq!(2, num_users);
        Ok(())
    }
}

mod test_keywords {
    use super::*;

    #[derive(Insertable)]
    #[diesel(table_name = schema::users_keywords)]
    struct NewUserKeyword {
        user_id: Uuid,
        keyword_id: i64,
    }

    #[tokio::test]
    #[allow(clippy::cast_possible_wrap)]
    async fn test_keywords_ok() -> Result<()> {
        let (_, state) = build_server_logged_in(default_config()).await?;
        let user_id = User::all(&state.mm).await?[0].id;
        let want_keywords = ["main:cheeses", "main:meat"];
        for kw in want_keywords {
            let (id, _name) = diesel::insert_into(schema::keywords::table)
                .values(schema::keywords::name.eq(kw))
                .get_result::<(i64, String)>(&mut state.mm.pool.get().await?)
                .await?;
            diesel::insert_into(schema::users_keywords::table)
                .values(&NewUserKeyword {
                    keyword_id: id,
                    user_id,
                })
                .execute(&mut state.mm.pool.get().await?)
                .await?;
        }

        let keywords = User::keywords(&state.mm, user_id).await?;

        let want = want_keywords
            .into_iter()
            .map(|name| Keyword {
                id: keywords
                    .iter()
                    .find(|kw| kw.name == name)
                    .map_or(1, |kw| kw.id),
                name: name.to_string(),
            })
            .collect::<Vec<_>>();
        pretty_assertions::assert_eq!(want, keywords);
        Ok(())
    }
}

#[tokio::test]
async fn test_user_new_ok() -> Result<()> {
    let state = create_app_state(default_config()).await;

    insert_user(&state.mm).await?;

    let user = User::get_user_by_email(&state.mm, &test_user_email())
        .await?
        .expect("test user should have been present");
    pretty_assertions::assert_eq!(user.email, test_user_email().into_inner());
    Ok(())
}

#[tokio::test]
async fn test_user_new_already_exists_err() -> Result<()> {
    let state = create_app_state(default_config()).await;
    insert_user(&state.mm).await?;

    let res = insert_user(&state.mm).await;

    assert!(res.is_err());
    Ok(())
}

#[tokio::test]
async fn test_delete_user_not_exist_ok() -> Result<()> {
    let state = create_app_state(default_config()).await;
    let user_id = Uuid::new_v4();

    match User::delete(&state.mm, user_id).await {
        Ok(()) => Err("An error was supposed to be thrown".into()),
        Err(_) => Ok(()),
    }
}

#[tokio::test]
async fn test_delete_user_exists_ok() -> Result<()> {
    let state = create_app_state(default_config()).await;
    let user = insert_user(&state.mm).await?;

    User::delete(&state.mm, user.id).await?;

    match User::get_user_by_email(&state.mm, &test_user_email()).await {
        Ok(_) => Ok(()),
        Err(err) => Err(err.into()),
    }
}

#[tokio::test]
async fn test_favourite_recipes() -> Result<()> {
    let (_, state) = build_server_logged_in(default_config()).await?;
    let user_id = User::all(&state.mm).await?[0].id;
    let settings = UserSettingDetails::get(&state.mm, user_id).await?;
    let (recipe1, _) = a_complete_recipe_for_create();
    let (mut recipe2, _) = a_complete_recipe_for_create();
    recipe2.name = "recipe 2".into();
    recipe2.is_favourite = true;
    let (mut recipe3, _) = a_complete_recipe_for_create();
    recipe3.name = "recipe 3".into();
    recipe3.is_favourite = true;
    let _ = Recipe::create(&state.mm, user_id, &recipe1, &settings).await?;
    let _ = Recipe::create(&state.mm, user_id, &recipe2, &settings).await?;
    let _ = Recipe::create(&state.mm, user_id, &recipe3, &settings).await?;

    let got = User::favourite_recipes(&state.mm, user_id).await?;

    let mut got = got.into_iter().map(|r| r.name).collect::<Vec<_>>();
    let mut expected = vec![recipe2, recipe3]
        .into_iter()
        .map(|r| r.name)
        .collect::<Vec<_>>();
    got.sort();
    expected.sort();
    pretty_assertions::assert_eq!(got, expected);
    Ok(())
}

#[tokio::test]
async fn test_get_user_by_id_ok() -> Result<()> {
    let state = create_app_state(default_config()).await;
    let user = insert_user(&state.mm).await?;

    let got_user = User::get_user_by_id(&state.mm, user.id)
        .await?
        .expect("user should have been present");

    pretty_assertions::assert_eq!(user.email, got_user.email);
    Ok(())
}

#[tokio::test]
async fn test_get_user_auth_by_email_ok() -> Result<()> {
    let state = create_app_state(default_config()).await;
    let user = insert_user(&state.mm).await?;

    let got_user = User::get_user_auth_by_email(&state.mm, &test_user_email())
        .await?
        .expect("user should have been present");

    pretty_assertions::assert_eq!(user.email, got_user.email);
    Ok(())
}

#[tokio::test]
async fn test_update_paper_size_ok() -> Result<()> {
    let state = create_app_state(default_config()).await;
    let user = insert_user(&state.mm).await?;

    user.update_paper_size(&state.mm, 2).await?;

    let got = UserSettingDetails::get(&state.mm, user.id).await?;
    assert_eq!(got.paper_size_id, 2);
    Ok(())
}

#[tokio::test]
async fn test_update_password_ok() -> Result<()> {
    let state = create_app_state(default_config()).await;
    let user = insert_user(&state.mm).await?;
    let password_before = String::from(&user.password_hash);

    user.update_password(&state.mm, Password::from_str("new password").unwrap())
        .await?;

    let password_after = User::get_user_by_id(&state.mm, user.id)
        .await?
        .expect("user should have been present")
        .password_hash;
    pretty_assertions::assert_ne!(password_before, password_after);
    Ok(())
}

#[tokio::test]
async fn test_update_password_by_user_id_ok() -> Result<()> {
    let state = create_app_state(default_config()).await;
    let user = insert_user(&state.mm).await?;
    let password_before = user.password_hash;

    User::update_password_by_user_id(
        &state.mm,
        user.id,
        Password::from_str("new password").unwrap(),
    )
    .await?;

    let user = User::get_user_by_id(&state.mm, user.id)
        .await?
        .expect("user should have been present");
    let password_after = user.password_hash;
    pretty_assertions::assert_ne!(password_before, password_after);
    Ok(())
}

#[tokio::test]
async fn test_update_remember_me_ok() -> Result<()> {
    let state = create_app_state(default_config()).await;
    let user = insert_user(&state.mm).await?;

    User::update_remember_me(&state.mm, user.id, true).await?;

    let user = User::get_user_by_id(&state.mm, user.id)
        .await?
        .expect("user should have been present");
    pretty_assertions::assert_eq!(user.is_remember_me, true);
    Ok(())
}

mod update_use_admin_credentials_providers {
    use super::*;

    struct Fixture {
        state: AppState,
        admin: User,
        non_admin: User,
    }

    impl Fixture {
        async fn new() -> Result<Self> {
            let state = create_app_state(default_config()).await;
            let admin = insert_user(&state.mm).await?;
            let non_admin = insert_other_user(&state.mm, "hello@test.com").await?;
            Ok(Self {
                state,
                admin,
                non_admin,
            })
        }

        async fn assert_settings(
            &self,
            user: &User,
            source_id: impl Into<Uuid>,
            uses_shared: bool,
            users_depend: bool,
        ) -> Result<()> {
            let settings = UserSettingDetails::get(&self.state.mm, user.id).await?;
            assert_eq!(
                settings.provider.provider_credentials_source_user_id,
                source_id.into()
            );
            assert_eq!(settings.provider.uses_shared_credentials, uses_shared);
            assert_eq!(settings.provider.users_depend_for_credentials, users_depend);
            Ok(())
        }
    }

    #[tokio::test]
    async fn test_use_admin_when_admin_sets_true_ok() -> Result<()> {
        let f = Fixture::new().await?;

        f.admin
            .update_use_admin_credentials_providers(&f.state.mm, true)
            .await?;

        f.assert_settings(&f.admin, f.admin.id, false, true).await?;
        f.assert_settings(&f.non_admin, f.admin.id, true, false)
            .await?;
        Ok(())
    }

    #[tokio::test]
    async fn test_use_admin_when_admin_sets_false_ok() -> Result<()> {
        let f = Fixture::new().await?;

        f.admin
            .update_use_admin_credentials_providers(&f.state.mm, false)
            .await?;

        f.assert_settings(&f.admin, f.admin.id, false, false)
            .await?;
        f.assert_settings(&f.non_admin, f.non_admin.id, false, false)
            .await?;
        Ok(())
    }

    #[tokio::test]
    async fn test_use_admin_when_not_admin_err() -> Result<()> {
        let f = Fixture::new().await?;

        let res = f
            .non_admin
            .update_use_admin_credentials_providers(&f.state.mm, true)
            .await;

        assert_matches!(res, Err(models::Error::AdminOnly));
        Ok(())
    }
}
