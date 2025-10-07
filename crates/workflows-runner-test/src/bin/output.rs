use serde_json::json;
use std::collections::BTreeMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output_path = std::env::var("__OUTPUT")?;
    let mut env_vars = std::env::vars().collect::<BTreeMap<_, _>>();
    let args = std::env::args().collect::<Vec<_>>();

    env_vars.remove("__OUTPUT");

    let mut map = BTreeMap::<String, String>::new();
    map.insert("env".into(), json!(env_vars).to_string());
    map.insert("args".into(), json!(args).to_string());

    let output = map
        .iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect::<Vec<_>>()
        .join("\n");

    std::fs::write(output_path, output)?;

    Ok(())
}
