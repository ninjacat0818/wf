#[cfg(not(feature = "std"))]
use alloc::string::String;
use core::ops::{Deref, DerefMut};
use indexmap::IndexMap;

#[derive(Debug, PartialEq, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct With(IndexMap<String, String>);

impl With {
    pub fn into_values_replaced_and_to_options<E: core::error::Error>(
        self,
        replacer: &mut impl FnMut(&mut String) -> Result<(), E>,
    ) -> Result<Vec<String>, E> {
        Ok(self.into_values_replaced(replacer)?.to_options())
    }

    pub fn into_values_replaced<E: core::error::Error>(
        mut self,
        replacer: &mut impl FnMut(&mut String) -> Result<(), E>,
    ) -> Result<Self, E> {
        for (_k, v) in self.iter_mut() {
            replacer(v)?;
        }
        Ok(self)
    }

    pub fn to_options(&self) -> Vec<String> {
        self.iter()
            .map(|(k, v)| match k.as_str() {
                k if k.len() == 1 => format!("-{}'{}'", k, v),
                k => format!("--{}='{}'", k, v),
            })
            .collect()
    }
}

impl Deref for With {
    type Target = IndexMap<String, String>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for With {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<Vec<(&str, &str)>> for With {
    fn from(vec: Vec<(&str, &str)>) -> Self {
        Self(vec.into_iter().map(|(k, v)| (k.into(), v.into())).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static RAW_WITH: &str = r#"
long-option-name1: long-option-value1
long-option-name2: long option value2
s: short-option-value1
e: ''
"#;

    #[test]
    fn serde() {
        let deserialized: With = serde_yaml::from_str(RAW_WITH).unwrap();
        let serialized = serde_yaml::to_string(&deserialized).unwrap();
        assert_eq!(RAW_WITH.trim(), serialized.trim());
    }

    #[test]
    fn to_options() {
        let with: With = serde_yaml::from_str(RAW_WITH).unwrap();

        let options = with.to_options();
        assert_eq!(
            options,
            vec![
                "--long-option-name1='long-option-value1'",
                "--long-option-name2='long option value2'",
                "-s'short-option-value1'",
                "-e''"
            ]
        );
    }
}
