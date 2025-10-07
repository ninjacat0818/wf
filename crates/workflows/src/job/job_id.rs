#[cfg(not(feature = "std"))]
use alloc::string::String;
use core::ops::Deref;
#[cfg(feature = "serde")]
use serde::{
    Deserialize, Deserializer,
    de::{self, Unexpected},
};

#[derive(Debug, PartialEq, Eq, Hash, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct JobId(String);

impl From<&str> for JobId {
    fn from(s: &str) -> Self {
        Self(s.into())
    }
}

impl Deref for JobId {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for JobId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        match String::deserialize(deserializer)? {
            s if s.is_empty() => Err(de::Error::invalid_length(s.len(), &"non-empty string")),
            s if !s
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') =>
            {
                Err(de::Error::invalid_value(
                    Unexpected::Str(&s),
                    &"ascii alphanumeric characters, hyphens, or underscores",
                ))
            }
            s if !s
                .chars()
                .next()
                .map(|c| c.is_ascii_alphanumeric() || c == '_')
                .unwrap_or(false) =>
            {
                Err(de::Error::invalid_value(
                    Unexpected::Str(&s),
                    &"Must start with an ascii alphanumeric character or an underscore",
                ))
            }
            s => Ok(JobId(s)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_id() {
        use serde_yaml::from_str;

        from_str::<JobId>("job-123").unwrap();
        from_str::<JobId>("_job-123").unwrap();

        let err = from_str::<JobId>("''").unwrap_err();
        let err_str = "invalid length 0, expected non-empty string";
        assert_eq!(err.to_string(), err_str);

        let err = from_str::<JobId>("'#'").unwrap_err();
        let err_str = "invalid value: string \"#\", expected ascii alphanumeric characters, hyphens, or underscores";
        assert_eq!(err.to_string(), err_str);

        let err = from_str::<JobId>("-job-123").unwrap_err();
        let err_str = "invalid value: string \"-job-123\", expected Must start with an ascii alphanumeric character or an underscore";
        assert_eq!(err.to_string(), err_str);
    }
}
