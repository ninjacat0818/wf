use core::ops::Deref;

#[derive(Debug, PartialEq, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Optional(pub bool);

impl Deref for Optional {
    type Target = bool;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum ChoiceType {
    String,
    Number,
}

#[derive(Debug, PartialEq, Clone)]
pub enum IoType {
    String(Optional),
    Boolean(Optional),
    Number(Optional),
    Choice(ChoiceType, Optional),
    Array(Box<IoType>, Optional),
    // Tuple(Vec<IoType>, Optional),
}

impl IoType {
    pub fn is_optional(&self) -> bool {
        match self {
            IoType::String(opt)
            | IoType::Boolean(opt)
            | IoType::Number(opt)
            | IoType::Choice(_, opt)
            | IoType::Array(_, opt) => **opt,
        }
    }

    #[cfg(feature = "jsonschema")]
    pub fn type_as_json_value(&self) -> serde_json::Value {
        match self {
            IoType::String(_) => serde_json::Value::String("string".into()),
            IoType::Boolean(_) => serde_json::Value::String("boolean".into()),
            IoType::Number(_) => serde_json::Value::String("number".into()),
            IoType::Array(_, _) => serde_json::Value::String("array".into()),
            // FIXME: Implement proper JSON schema representation for choice types
            IoType::Choice(_, _) => serde_json::Value::String("string".into()),
        }
    }

    #[cfg(feature = "jsonschema")]
    pub fn array_inner_type_as_json_value(&self) -> Option<serde_json::Value> {
        match self {
            IoType::Array(inner, _) => Some(inner.type_as_json_value()),
            _ => None,
        }
    }
}

#[cfg(feature = "serde")]
impl serde::ser::Serialize for IoType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    {
        let s = match self {
            IoType::String(Optional(false)) => "string",
            IoType::String(Optional(true)) => "string?",
            IoType::Boolean(Optional(false)) => "boolean",
            IoType::Boolean(Optional(true)) => "boolean?",
            IoType::Number(Optional(false)) => "number",
            IoType::Number(Optional(true)) => "number?",
            IoType::Choice(inner, Optional(false)) => match inner {
                ChoiceType::String => "choice<string>",
                ChoiceType::Number => "choice<number>",
            },
            IoType::Choice(inner, Optional(true)) => match inner {
                ChoiceType::String => "choice<string>?",
                ChoiceType::Number => "choice<number>?",
            },
            IoType::Array(inner, Optional(false)) => match **inner {
                IoType::String(_) => "array<string>",
                IoType::Boolean(_) => "array<boolean>",
                IoType::Number(_) => "array<number>",
                _ => return Err(serde::ser::Error::custom("unsupported inner type")),
            },
            IoType::Array(inner, Optional(true)) => match **inner {
                IoType::String(_) => "array<string>?",
                IoType::Boolean(_) => "array<boolean>?",
                IoType::Number(_) => "array<number>?",
                _ => return Err(serde::ser::Error::custom("unsupported inner type")),
            },
        };
        serializer.serialize_str(s)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::de::Deserialize<'de> for IoType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        struct IoTypeVisitor;

        impl<'de> serde::de::Visitor<'de> for IoTypeVisitor {
            type Value = IoType;

            fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result {
                formatter.write_str("a string representing the input type")
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "string" => Ok(IoType::String(Optional(false))),
                    "string?" => Ok(IoType::String(Optional(true))),
                    "boolean" => Ok(IoType::Boolean(Optional(false))),
                    "boolean?" => Ok(IoType::Boolean(Optional(true))),
                    "number" => Ok(IoType::Number(Optional(false))),
                    "number?" => Ok(IoType::Number(Optional(true))),
                    _ if value.starts_with("choice") => {
                        // Example format: "choice<string>" or "choice<number>?"
                        if let Some(inner_type) = value
                            .trim_end_matches("?")
                            .strip_prefix("choice<")
                            .and_then(|s| s.strip_suffix('>'))
                        {
                            let choice_type = match inner_type {
                                "string" => ChoiceType::String,
                                "number" => ChoiceType::Number,
                                _ => {
                                    return Err(E::custom(format!(
                                        "unknown choice type: {}",
                                        inner_type
                                    )));
                                }
                            };
                            Ok(IoType::Choice(choice_type, Optional(value.ends_with('?'))))
                        } else {
                            Err(E::custom(format!("invalid choice type format: {}", value)))
                        }
                    }
                    _ if value.starts_with("array") => {
                        // Example format: "array<string>"
                        if let Some(inner_type) = value
                            .trim_end_matches("?")
                            .strip_prefix("array<")
                            .and_then(|s| s.strip_suffix('>'))
                        {
                            let inner_input_type: IoType = match inner_type {
                                "string" => IoType::String(Optional(false)),
                                "boolean" => IoType::Boolean(Optional(false)),
                                "number" => IoType::Number(Optional(false)),
                                _ => {
                                    return Err(E::custom(format!(
                                        "unknown inner type: {}",
                                        inner_type
                                    )));
                                }
                            };
                            Ok(IoType::Array(
                                Box::new(inner_input_type),
                                Optional(value.ends_with("?")),
                            ))
                        } else {
                            Err(E::custom(format!("invalid array type format: {}", value)))
                        }
                    }
                    _ => Err(E::custom(format!("unknown input type: {}", value))),
                }
            }
        }

        deserializer.deserialize_str(IoTypeVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serde() {
        let deserialized: IoType = serde_yaml::from_str("string").unwrap();
        assert!(matches!(deserialized, IoType::String(Optional(false))));
        let serialized = serde_yaml::to_string(&deserialized).unwrap();
        assert_eq!(serialized, "string\n");

        let deserialized: IoType = serde_yaml::from_str("string?").unwrap();
        assert!(matches!(deserialized, IoType::String(Optional(true))));
        let serialized = serde_yaml::to_string(&deserialized).unwrap();
        assert_eq!(serialized, "string?\n");
    }
}
