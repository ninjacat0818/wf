use std::str::FromStr;
use std::fmt::Display;

#[derive(Debug, Clone)]
pub enum PathOrUrl {
    Path(std::path::PathBuf),
    Url(url::Url),
}

impl Display for PathOrUrl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PathOrUrl::Path(p) => write!(f, "{}", p.display()),
            PathOrUrl::Url(u) => write!(f, "{}", u),
        }
    }
}

impl FromStr for PathOrUrl {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Ok(url) = url::Url::parse(s) {
            Ok(PathOrUrl::Url(url))
        } else {
            Ok(PathOrUrl::Path(std::path::PathBuf::from(s)))
        }
    }
}
