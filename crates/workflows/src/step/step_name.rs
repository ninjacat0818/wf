use std::ops::Deref;

#[derive(Debug, PartialEq, Clone, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct StepName(String);

impl From<&str> for StepName {
    fn from(s: &str) -> Self {
        Self(s.into())
    }
}

impl Deref for StepName {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
