use derive_more::From;

use support::impl_display_as_debug;

/// Result type for errors related to the models.
pub type Result<T> = core::result::Result<T, Error>;

/// Enumeration of errors related to the models.
#[derive(Debug, From)]
pub enum Error {
    AdminOnly,
    DuplicateEntity,
    DuplicateEntityWithID(i64),
    EmptyInput,
    EntityNotFound {
        entity: &'static str,
        id: String,
    },
    File(String),
    InvalidCssSelector,
    InvalidTimezone,
    InvalidZipArchive,
    NameExists,
    NoFileInZip,
    NoNeedToUpdateNutrition,
    NoSearch,
    Support(String),
    Time,
    ThemeNotFound,
    UnknownSource,

    // Modules
    #[from]
    Config(config::Error),
    #[from]
    Nutrition(nutrition::Error),
    #[from]
    Scraper(recipya_scraper::Error),
    #[from]
    Secrets(secrets::Error),
    #[from]
    Repository(repository::Error),
    #[from]
    Reqwest(reqwest::Error),
    #[from]
    Pwd(auth::pwd::Error),

    // Externals
    Diesel(String),
    #[from]
    Fmt(std::fmt::Error),
    #[from]
    Io(std::io::Error),
    #[from]
    Jiff(jiff::Error),
    #[from]
    Math(math::Error),
    #[from]
    SimdJson(simd_json::Error),
    #[from]
    Run(diesel_async::pooled_connection::bb8::RunError),
    #[from]
    SerdeJson(serde_json::Error),
    #[from]
    Zip(zip::result::ZipError),
}

impl From<diesel::result::Error> for Error {
    fn from(value: diesel::result::Error) -> Self {
        Self::Diesel(value.to_string())
    }
}

impl_display_as_debug!(Error);

impl std::error::Error for Error {}
