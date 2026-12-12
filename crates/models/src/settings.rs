use diesel::dsl::exists;
use diesel::prelude::*;
use diesel::{Identifiable, Queryable, Selectable, SelectableHelper};
use diesel_async::RunQueryDsl;
use jiff::tz::TimeZone;
use uuid::Uuid;

use math::cooking::units::system::MeasurementSystem;
use nutrition::{NutritionDataSource, tables::NutritionSource};
use repository::{ModelManager, schema};

use crate::paper::{PaperSize, PaperSizes};
use crate::theme::Theme;
use crate::{Error, Result};

/// A row of the user's preferences stored in the `user_settings` table.
#[allow(dead_code)]
#[derive(Clone, Debug, Queryable, Identifiable, Selectable)]
#[diesel(table_name = schema::user_settings)]
#[diesel(belongs_to(MeasurementSystem))]
#[diesel(belongs_to(PaperSize))]
#[diesel(belongs_to(User))]
#[diesel(check_for_backend(diesel::pg::Pg))]
struct UserSetting {
    id: i64,
    user_id: Uuid,
    measurement_system_id: i16,
    nutrition_source_id: i16,
    bold_ingredients: bool,
    convert_automatically: bool,
    cookbooks_view: i32,
    default_theme: i32,
    language_id: i64,
    selected_theme: i32,
    paper_size_id: i16,
    timezone: String,
    provider_credentials_source_user_id: Option<Uuid>,
}

/// A user's settings with related data resolved into domain types.
#[derive(Debug, Eq, PartialEq)]
pub struct UserSettingDetails {
    pub user_id: Uuid,
    pub measurement_system: MeasurementSystem,
    pub nutrition_source: NutritionDataSource,
    pub nutrition_sources: Vec<NutritionSource>,
    pub is_bold_ingredients: bool,
    pub is_convert_automatically: bool,
    pub cookbooks_view: i32,
    pub default_theme: Theme,
    pub selected_theme: Theme,
    pub selected_locale: String,
    pub paper_size_id: i16,
    pub paper_sizes: PaperSizes,
    pub timezone: TimeZone,
    pub provider: ProviderSettings,
}

/// Describes whose provider credentials a user relies on, and who relies on theirs.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct ProviderSettings {
    /// Owner of the credentials this user uses. Equals `user_id` when using their own.
    pub provider_credentials_source_user_id: Uuid,
    pub uses_shared_credentials: bool,
    pub users_depend_for_credentials: bool,
}

impl Default for UserSettingDetails {
    fn default() -> Self {
        Self {
            user_id: Uuid::nil(),
            measurement_system: MeasurementSystem::default(),
            nutrition_source: NutritionDataSource::default(),
            nutrition_sources: Vec::new(),
            is_bold_ingredients: false,
            is_convert_automatically: false,
            cookbooks_view: 0,
            default_theme: Theme::default(),
            selected_theme: Theme::default(),
            selected_locale: "en-CA".into(),
            paper_size_id: 0,
            paper_sizes: PaperSizes::default(),
            timezone: TimeZone::UTC,
            provider: ProviderSettings::default(),
        }
    }
}

impl UserSettingDetails {
    /// Retrieves the user settings for the given user ID from the database.
    pub async fn get(mm: &ModelManager, user_id: Uuid) -> Result<Self> {
        use schema::user_settings::dsl as s;

        let mut conn = mm.pool.get().await?;

        let settings: UserSetting = schema::user_settings::table
            .filter(schema::user_settings::user_id.eq(user_id))
            .select(UserSetting::as_select())
            .first(&mut conn)
            .await?;

        let default_theme_name: Theme = schema::themes::table
            .find(settings.default_theme)
            .select(schema::themes::name)
            .first::<String>(&mut conn)
            .await?
            .parse()
            .map_err(|_| Error::ThemeNotFound)?;

        let selected_theme_name: Theme = schema::themes::table
            .find(settings.selected_theme)
            .select(schema::themes::name)
            .first::<String>(&mut conn)
            .await?
            .parse()
            .map_err(|_| Error::ThemeNotFound)?;

        let selected_i18n_code: String = schema::languages::table
            .filter(schema::languages::id.eq(settings.language_id))
            .select(schema::languages::locale)
            .first(&mut conn)
            .await?;

        let users_depend_for_credentials: bool = diesel::select(exists(
            s::user_settings.filter(s::provider_credentials_source_user_id.eq(user_id)),
        ))
        .get_result(&mut conn)
        .await?;

        drop(conn);

        let source_id = settings.provider_credentials_source_user_id;

        Ok(Self {
            user_id,
            measurement_system: MeasurementSystem::from_id(settings.measurement_system_id)?,
            nutrition_source: NutritionDataSource::from(settings.nutrition_source_id),
            nutrition_sources: NutritionSource::all(mm).await?,
            is_bold_ingredients: settings.bold_ingredients,
            is_convert_automatically: settings.convert_automatically,
            cookbooks_view: settings.cookbooks_view,
            default_theme: default_theme_name,
            selected_theme: selected_theme_name,
            selected_locale: selected_i18n_code,
            paper_size_id: settings.paper_size_id,
            paper_sizes: PaperSize::get_all(mm).await?,
            timezone: TimeZone::get(&settings.timezone).unwrap_or(TimeZone::UTC),
            provider: ProviderSettings {
                provider_credentials_source_user_id: source_id.unwrap_or(user_id),
                uses_shared_credentials: source_id.is_some(),
                users_depend_for_credentials,
            },
        })
    }

    /// Returns the timezone name without the "Etc/" prefix.
    pub fn tz_name(&self) -> String {
        self.timezone
            .iana_name()
            .map_or_default(|s| s.trim_start_matches("Etc/").to_string())
    }
}
