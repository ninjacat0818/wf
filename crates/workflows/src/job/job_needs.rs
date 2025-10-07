use super::job_id::JobId;
use indexmap::IndexSet;
use std::ops::{Deref, DerefMut};

#[derive(Debug, PartialEq, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct JobNeeds(IndexSet<JobId>);

impl From<Vec<JobId>> for JobNeeds {
    fn from(vec: Vec<JobId>) -> Self {
        Self(vec.into_iter().collect())
    }
}

impl From<Vec<&str>> for JobNeeds {
    fn from(vec: Vec<&str>) -> Self {
        Self(vec.into_iter().map(|s| JobId::from(s)).collect())
    }
}

impl Deref for JobNeeds {
    type Target = IndexSet<JobId>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for JobNeeds {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
