use tempfile::{NamedTempFile, TempDir, tempdir};

#[derive(Debug)]
pub struct Preopened {
    pub dir: TempDir,
    pub output: NamedTempFile,
}

impl Preopened {
    pub fn new() -> std::io::Result<Self> {
        let dir = tempdir()?;
        let output = NamedTempFile::new_in(&dir)?;
        Ok(Preopened { dir, output })
    }
}
