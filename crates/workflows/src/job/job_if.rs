use core::ops::Deref;

#[derive(Debug, PartialEq, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct JobIf(String);

impl From<&str> for JobIf {
    fn from(s: &str) -> Self {
        Self(s.into())
    }
}

impl Deref for JobIf {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
