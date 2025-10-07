use indexmap::IndexMap;
use std::ops::{Deref, DerefMut};

#[derive(Debug, PartialEq, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct JobOutputs(IndexMap<String, String>);

impl From<Vec<(&str, &str)>> for JobOutputs {
    fn from(vec: Vec<(&str, &str)>) -> Self {
        Self(vec.into_iter().map(|(k, v)| (k.into(), v.into())).collect())
    }
}

impl Deref for JobOutputs {
    type Target = IndexMap<String, String>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for JobOutputs {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
