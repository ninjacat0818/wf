use std::ops::Deref;

#[derive(Debug, PartialEq, Clone, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct StepIf(String);

impl From<&str> for StepIf {
    fn from(s: &str) -> Self {
        Self(s.into())
    }
}

impl Deref for StepIf {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
