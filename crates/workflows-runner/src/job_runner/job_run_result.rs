#[derive(Debug, Clone, Default)]
pub struct JobRunResult {
    pub skipped: bool,
    pub outputs: Option<rhai::Map>,
}

impl JobRunResult {
    pub fn skipped() -> Self {
        JobRunResult {
            skipped: true,
            outputs: None,
        }
    }

    pub fn new(outputs: Option<rhai::Map>) -> Self {
        JobRunResult {
            skipped: false,
            outputs,
        }
    }
}

impl Into<rhai::Dynamic> for &JobRunResult {
    fn into(self) -> rhai::Dynamic {
        let mut map = rhai::Map::new();
        map.insert("skipped".into(), self.skipped.into());
        map.insert(
            "outputs".into(),
            self.outputs
                .as_ref()
                .map_or(rhai::Dynamic::UNIT, |o| o.clone().into()),
        );
        rhai::Dynamic::from_map(map)
    }
}
