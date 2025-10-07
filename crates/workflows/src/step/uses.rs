use url::Url;

#[derive(Debug, PartialEq, Clone)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(untagged)
)]
pub enum Uses {
    Url(Url),
    #[cfg(feature = "std")]
    Path(std::path::PathBuf),
    #[cfg(not(feature = "std"))]
    Path(String),
}

impl From<&str> for Uses {
    fn from(s: &str) -> Self {
        match Url::parse(s) {
            Ok(url) => Uses::Url(url),
            #[cfg(feature = "std")]
            Err(_) => Uses::Path(std::path::PathBuf::from(s)),
            #[cfg(not(feature = "std"))]
            Err(_) => Uses::Path(s.to_string()),
        }
    }
}

impl Default for Uses {
    fn default() -> Self {
        Uses::Path(
            #[cfg(feature = "std")]
            std::path::PathBuf::new(),
            #[cfg(not(feature = "std"))]
            String::new(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serde() {
        use std::path::Path;

        let deserialized: Uses = serde_yaml::from_str("https://example.com").unwrap();
        assert!(matches!(&deserialized, Uses::Url(url) if url.as_str() == "https://example.com/"));

        let serialized = serde_yaml::to_string(&deserialized).unwrap();
        assert_eq!(serialized, "https://example.com/\n");

        let deserialized: Uses = serde_yaml::from_str("./foo").unwrap();
        assert!(matches!(&deserialized, Uses::Path(path) if path.as_path() == Path::new("./foo")));

        let serialized = serde_yaml::to_string(&deserialized).unwrap();
        assert_eq!(serialized, "./foo\n");
    }
}
