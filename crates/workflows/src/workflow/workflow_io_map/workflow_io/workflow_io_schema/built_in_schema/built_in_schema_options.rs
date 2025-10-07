mod number;

use indexmap::IndexSet;
use number::Number;

#[derive(Debug, PartialEq, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[serde(untagged)]
pub enum BuiltInSchemaOptions {
    String(IndexSet<String>),
    Number(IndexSet<Number>),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serde() {
        let raw: &str = r#"- 0
- -1
- 2.0
- 3.01
"#;

        let deserialized: BuiltInSchemaOptions = serde_yaml::from_str(raw).unwrap();
        let serialized = serde_yaml::to_string(&deserialized).unwrap();
        assert_eq!(raw, serialized);
    }
}
