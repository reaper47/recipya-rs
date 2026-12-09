use derive_more::From;

use crate::impl_display_as_debug;

/// Result type for errors related to types.
pub type Result<T> = core::result::Result<T, Error>;

/// Enumeration of errors related to types.
#[derive(Debug, From)]
pub enum Error {
    EmptyInput,
}

impl_display_as_debug!(Error);

impl std::error::Error for Error {}
