#[cfg(not(feature = "std"))]
use alloc::{string::String, vec::Vec};
use core::ops::{Deref, DerefMut};

#[derive(Debug, PartialEq, Clone, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct Args(Vec<String>);

impl Args {
    pub fn into_replaced<E: std::error::Error>(
        mut self,
        replacer: &mut impl FnMut(&mut String) -> Result<(), E>,
    ) -> Result<Self, E> {
        for arg in self.iter_mut() {
            replacer(arg)?;
        }
        Ok(self)
    }
}

impl Deref for Args {
    type Target = Vec<String>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Args {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<Vec<String>> for Args {
    fn from(vec: Vec<String>) -> Self {
        Self(vec)
    }
}

impl From<Vec<&str>> for Args {
    fn from(vec: Vec<&str>) -> Self {
        Self(vec.into_iter().map(|s| s.into()).collect())
    }
}
