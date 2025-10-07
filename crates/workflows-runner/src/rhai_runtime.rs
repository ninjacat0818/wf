use std::sync::{LazyLock, Arc, Mutex};

pub static RHAI_ENGINE: LazyLock<rhai::Engine> = LazyLock::new(|| {
    let mut engine = rhai::Engine::new();
    engine
});

#[cfg(test)]
mod tests {
    use super::*;
    use rhai::{EvalAltResult, Scope};
    use serde_json::json;

    #[test]
    fn playground() -> Result<(), Box<EvalAltResult>> {
        let mut scope = Scope::new();
        let mut map = RHAI_ENGINE.parse_json(json!({ "y": 40 }).to_string(), false)?;
        let mut map = Arc::new(Mutex::new(map));
        scope.push("x", map);

        let map = RHAI_ENGINE.parse_json(json!({"z": 40}).to_string(), false)?;
        scope
            .get_mut("x")
            .unwrap()
            .as_map_mut()
            .unwrap()
            .insert("z".into(), map.into());

        println!("{:?}", RHAI_ENGINE.eval_expression_with_scope::<rhai::Dynamic>(&mut scope, "x")?);

        Ok(())
    }

    #[test]
    fn test() -> Result<(), Box<EvalAltResult>> {
        let mut scope = {
            let ctx = json!({"inputs": json!({})});
            let map = RHAI_ENGINE.parse_json(ctx.to_string(), true)?;
            let mut scope = rhai::Scope::new();
            scope.push("ctx", map);
            scope
        };

        let result: rhai::Dynamic = RHAI_ENGINE.eval_expression_with_scope(&mut scope, "inputs")?;
        println!("{}", result);
        Ok(())
    }
}
