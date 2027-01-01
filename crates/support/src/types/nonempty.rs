use std::{fmt, str::FromStr};

use crate::types::Error;

/// A vector that always contains at least one element.
#[derive(Debug, Clone)]
pub struct NonEmptyVec<T>(Vec<T>);

impl<T> TryFrom<Vec<T>> for NonEmptyVec<T> {
    type Error = Error;

    fn try_from(value: Vec<T>) -> Result<Self, Self::Error> {
        if value.is_empty() {
            Err(Error::EmptyInput)
        } else {
            Ok(Self(value))
        }
    }
}

impl<T> AsRef<[T]> for NonEmptyVec<T> {
    fn as_ref(&self) -> &[T] {
        &self.0
    }
}

impl<T: fmt::Debug> fmt::Display for NonEmptyVec<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

/// A string that is never empty.
#[derive(Debug, Clone)]
pub struct NonEmptyString(String);

impl FromStr for NonEmptyString {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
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
    fn test_vector_is_empty() {
        let got = NonEmptyVec::try_from(Vec::<i64>::new());

        assert!(got.is_err());
    }

    #[test]
    fn test_vector_contains_elements() {
        let got = NonEmptyVec::try_from(vec![1, 2, 3]).unwrap();

        assert_eq!(got.as_ref(), &[1, 2, 3]);
    }

    #[test]
    fn test_string_is_empty() {
        let got = NonEmptyString::from_str("   ");

        assert!(got.is_err());
    }

    #[test]
    fn test_string_is_not_empty() {
        let got = NonEmptyString::from_str("hello josh").unwrap();

        assert_eq!(got.as_ref(), "hello josh");
    }
}
