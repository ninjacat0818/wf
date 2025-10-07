use core::ops::{Deref, DerefMut};
use indexmap::IndexMap;

#[derive(Debug, PartialEq, Clone, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct Env(IndexMap<String, String>);

impl Env {
    pub fn to_vec(&self) -> Vec<(String, String)> {
        self.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }

    pub fn into_value_replaced<E: std::error::Error>(
        mut self,
        replacer: &mut impl FnMut(&mut String) -> Result<(), E>,
    ) -> Result<Self, E> {
        for (_k, v) in self.iter_mut() {
            replacer(v)?;
        }
        Ok(self)
    }
}

impl Deref for Env {
    type Target = IndexMap<String, String>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Env {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<Vec<(String, String)>> for Env {
    fn from(vec: Vec<(String, String)>) -> Self {
        Self(vec.into_iter().collect())
    }
}

impl From<Vec<(&str, &str)>> for Env {
    fn from(vec: Vec<(&str, &str)>) -> Self {
        Self(vec.into_iter().map(|(k, v)| (k.into(), v.into())).collect())
    }
}
