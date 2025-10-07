#[derive(Debug)]
pub struct StepRunData {
    pub outputs: rhai::Map,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Default)]
pub struct StepRunResult {
    pub skipped: bool,
    pub data: Option<StepRunData>,
}

impl StepRunResult {
    pub fn skipped() -> Self {
        StepRunResult {
            skipped: true,
            data: None,
        }
    }

    pub fn new(output: rhai::Map, stdout: String, stderr: String) -> Self {
        StepRunResult {
            skipped: false,
            data: Some(StepRunData {
                outputs: output,
                stdout,
                stderr,
            }),
        }
    }
}

impl Into<rhai::Dynamic> for &StepRunResult {
    fn into(self) -> rhai::Dynamic {
        let mut map = rhai::Map::new();
        map.insert("skipped".into(), self.skipped.into());
        map.insert(
            "outputs".into(),
            self.data
                .as_ref()
                .map_or(rhai::Dynamic::UNIT, |d| d.outputs.clone().into()),
        );
        rhai::Dynamic::from_map(map)
    }
}
