#[cfg(not(feature = "std"))]
use alloc::string::String;
use core::ops::Deref;

#[derive(Debug, PartialEq, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct JobName(String);

impl From<&str> for JobName {
    fn from(s: &str) -> Self {
        Self(s.into())
    }
}

impl Deref for JobName {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
