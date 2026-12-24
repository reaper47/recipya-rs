use derive_more::From;

use support::impl_display_as_debug;

/// Result type for errors related to AI.
pub type Result<T> = core::result::Result<T, Error>;

/// Enumeration of errors related to AI.
#[derive(Debug, From)]
pub enum Error {
    FailResolveAdapterKind(String),
    ExtractRecipeFromText,

    #[from]
    GenAi(genai::Error),
    #[from]
    Secrets(secrets::Error),
}

impl_display_as_debug!(Error);

impl std::error::Error for Error {}
