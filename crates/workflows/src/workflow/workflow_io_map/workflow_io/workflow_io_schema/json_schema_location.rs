use crate::error::WorkflowsResult;
use url::Url;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum JsonSchemaLocation {
    Url(Url),
    #[cfg(feature = "std")]
    Path(std::path::PathBuf),
    #[cfg(not(feature = "std"))]
    Path(String),
}

#[cfg(feature = "jsonschema")]
impl JsonSchemaLocation {
    pub fn get_schema(&self) -> WorkflowsResult<serde_json::Value> {
        match self {
            #[cfg(all(feature = "reqwest"))]
            JsonSchemaLocation::Url(url) => {
                let resp = reqwest::blocking::get(url.as_str())?;
                Ok(serde_json::from_reader(
                    #[cfg(feature = "std")]
                    std::io::BufReader::new(resp),
                    #[cfg(not(feature = "std"))]
                    resp,
                )?)
            }
            #[cfg(not(feature = "reqwest"))]
            JsonSchemaLocation::Url(_) => panic!("http feature is not enabled"),
            #[cfg(feature = "std")]
            JsonSchemaLocation::Path(path) => {
                use std::{fs::File, io::BufReader};
                Ok(serde_json::from_reader(BufReader::new(File::open(path)?))?)
            }
            #[cfg(not(feature = "std"))]
            JsonSchemaLocation::Path(_) => panic!("std feature is not enabled"),
        }
    }

    pub async fn get_schema_async(&self) -> WorkflowsResult<serde_json::Value> {
        match self {
            JsonSchemaLocation::Url(url) => Ok(reqwest::get(url.as_str()).await?.json().await?),
            #[cfg(feature = "std")]
            JsonSchemaLocation::Path(path) => Ok(serde_json::from_str(
                &tokio::fs::read_to_string(path).await?,
            )?),
            #[cfg(not(feature = "std"))]
            JsonSchemaLocation::Path(_) => panic!("std feature is not enabled"),
        }
    }
}

#[cfg(feature = "serde")]
impl serde::ser::Serialize for JsonSchemaLocation {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    {
        match self {
            JsonSchemaLocation::Url(url) => url.as_str().serialize(serializer),
            #[cfg(feature = "std")]
            JsonSchemaLocation::Path(path) => path.to_str().unwrap().serialize(serializer),
            #[cfg(not(feature = "std"))]
            JsonSchemaLocation::Path(path) => path.as_str().serialize(serializer),
        }
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::de::Deserialize<'de> for JsonSchemaLocation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        struct JsonSchemaLocationVisitor;

        impl<'de> serde::de::Visitor<'de> for JsonSchemaLocationVisitor {
            type Value = JsonSchemaLocation;

            fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result {
                formatter.write_str("a string representing the input type")
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match url::Url::parse(value) {
                    Ok(url) => Ok(JsonSchemaLocation::Url(url)),
                    #[cfg(feature = "std")]
                    Err(_) => Ok(JsonSchemaLocation::Path(std::path::PathBuf::from(value))),
                    #[cfg(not(feature = "std"))]
                    Err(_) => Ok(JsonSchemaLocation::Path(value.to_string())),
                }
            }
        }

        deserializer.deserialize_str(JsonSchemaLocationVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serde() {
        let raw_url = "https://example.com/schema.json\n";
        let deserialized: JsonSchemaLocation = serde_yaml::from_str(raw_url).unwrap();
        assert!(matches!(deserialized, JsonSchemaLocation::Url(_)));
        assert_eq!(serde_yaml::to_string(&deserialized).unwrap(), raw_url);

        let raw_path = "path/to/schema.json\n";
        let deserialized: JsonSchemaLocation = serde_yaml::from_str(raw_path).unwrap();
        assert!(matches!(deserialized, JsonSchemaLocation::Path(_)));
        assert_eq!(serde_yaml::to_string(&deserialized).unwrap(), raw_path);
    }

}
