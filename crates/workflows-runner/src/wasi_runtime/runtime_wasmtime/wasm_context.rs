use super::component_run_states::ComponentRunStates;
use std::sync::LazyLock;
use wasmtime::component::Linker;
use wasmtime::*;

pub static WASM_CONTEXT: LazyLock<WasmContext> =
    LazyLock::new(|| WasmContext::new().expect("Failed to create WasmContext"));

pub struct WasmContext {
    pub engine: Engine,
    pub linker: Linker<ComponentRunStates>,
}

impl WasmContext {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut config = Config::new();
        config.async_support(true);
        let engine = Engine::new(&config)?;
        let mut linker = Linker::new(&engine);
        wasmtime_wasi::p2::add_to_linker_async(&mut linker)?;
        Ok(WasmContext { engine, linker })
    }
}
