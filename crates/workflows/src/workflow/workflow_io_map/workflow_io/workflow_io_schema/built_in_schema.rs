mod built_in_schema_options;
mod io_type;

use built_in_schema_options::BuiltInSchemaOptions;
use io_type::IoType;

#[derive(Debug, PartialEq, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct BuiltInSchema {
    r#type: IoType,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    options: Option<BuiltInSchemaOptions>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    description: Option<String>,
}

impl BuiltInSchema {
    pub fn is_required(&self) -> bool {
        !self.r#type.is_optional()
    }

    #[cfg(feature = "jsonschema")]
    pub fn to_json_schema(&self) -> serde_json::Value {
        use serde_json::{Value, json};

        let mut schema = serde_json::Map::new();

        if let Some(options) = &self.options {
            schema.insert("enum".into(), json!(options));
        } else {
            let value = self.r#type.type_as_json_value();
            schema.insert("type".into(), value.clone());
            if value == "array" {
                schema.insert(
                    "items".into(),
                    json!({"type": self.r#type.array_inner_type_as_json_value().unwrap_or_default()}),
                );
            }
        };

        if let Some(description) = &self.description {
            schema.insert("description".into(), Value::String(description.clone()));
        }

        schema.into()
    }
}

impl<'de> serde::de::Deserialize<'de> for BuiltInSchema {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        #[derive(serde::Deserialize)]
        struct Helper {
            r#type: IoType,
            options: Option<BuiltInSchemaOptions>,
            description: Option<String>,
        }

        let helper = Helper::deserialize(deserializer)?;

        let msg1 = "Options must be provided for Choice type";
        let msg2 = "Options can only be provided for Choice type";
        let msg3 = "Options must be a list of strings for Choice<string> type";
        let msg4 = "Options must be a list of numbers for Choice<number> type";

        type Options = BuiltInSchemaOptions;
        use io_type::ChoiceType as Ct;
        use serde::de::Error;

        match &helper.r#type {
            IoType::Choice(_, _) if helper.options.is_none() => Err(Error::custom(msg1)),
            IoType::Choice(choice_type, _) => match choice_type {
                Ct::String if !matches!(helper.options.as_ref().unwrap(), Options::String(_)) => {
                    Err(Error::custom(msg3))
                }
                Ct::Number if !matches!(helper.options.as_ref().unwrap(), Options::Number(_)) => {
                    Err(Error::custom(msg4))
                }
                _ => Ok(()),
            },
            _ if helper.options.is_some() => Err(Error::custom(msg2)),
            _ => Ok(()),
        }?;

        Ok(BuiltInSchema {
            r#type: helper.r#type,
            options: helper.options,
            description: helper.description,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::io_type::Optional;
    use super::*;

    #[test]
    fn to_json_schema() {
        let schema = BuiltInSchema {
            r#type: IoType::String(Optional(false)),
            options: None,
            description: Some("A string input".into()),
        };

        let actual = serde_json::json!({
            "type": "string",
            "description": "A string input"
        });

        assert_eq!(schema.to_json_schema(), actual);
    }

    #[test]
    fn serde() {
        let raw_schema = r#"type: choice<string>
options:
- option1
- option2
description: A choice input with strings
"#;
        let deserialized: BuiltInSchema = serde_yaml::from_str(raw_schema).unwrap();
        let serialized = serde_yaml::to_string(&deserialized).unwrap();
        assert_eq!(serialized, raw_schema);

        let raw_schema = r#"type: choice<number>
options:
- 0
- 1.0
- -2
- 3.14
description: A choice input with numbers
"#;
        let deserialized: BuiltInSchema = serde_yaml::from_str(raw_schema).unwrap();
        let serialized = serde_yaml::to_string(&deserialized).unwrap();
        assert_eq!(serialized, raw_schema);
    }
}
