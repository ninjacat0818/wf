use super::job::*;
use core::ops::Deref;
use indexmap::IndexMap;

#[derive(Debug, PartialEq, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[serde(transparent)]
pub struct Jobs(IndexMap<JobId, Job>);

impl Deref for Jobs {
    type Target = IndexMap<JobId, Job>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(feature = "serde_yaml")]
impl TryFrom<&str> for Jobs {
    type Error = serde_yaml::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        serde_yaml::from_str(value)
    }
}
