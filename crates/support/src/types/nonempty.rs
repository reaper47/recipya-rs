use std::fmt;

use crate::types::Error;

/// A string that is never empty.
#[derive(Debug, Clone)]
pub struct NonEmptyString(String);

impl TryFrom<&str> for NonEmptyString {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let v = value.trim();
        if v.is_empty() {
            Err(Error::EmptyInput)
        } else {
            Ok(Self(v.to_string()))
        }
    }
}

impl AsRef<str> for NonEmptyString {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for NonEmptyString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_is_empty() {
        let got = NonEmptyString::try_from("   ");

        assert!(got.is_err());
    }

    #[test]
    fn test_string_is_not_empty() {
        let got = NonEmptyString::try_from("hello josh").unwrap();

        assert_eq!(got.as_ref(), "hello josh");
    }
}
