use std::path::Path;
use wasmtime::component::{Component, ResourceTable};
use wasmtime::*;
pub use wasmtime_wasi::WasiCtx;
use wasmtime_wasi::p2::bindings::Command;

use super::component_run_states::ComponentRunStates;
use super::wasm_context::WASM_CONTEXT;

pub struct ComponentRunner {
    store: Store<ComponentRunStates>,
}

impl ComponentRunner {
    pub fn new(wasi_ctx: WasiCtx) -> Self {
        ComponentRunner {
            store: Store::new(
                &WASM_CONTEXT.engine,
                ComponentRunStates {
                    wasi_ctx,
                    resource_table: ResourceTable::new(),
                },
            ),
        }
    }

    pub async fn run_component_from_file(
        &mut self,
        path: impl AsRef<Path>,
    ) -> wasmtime::Result<()> {
        let component = Component::from_file(&WASM_CONTEXT.engine, path)?;
        let command =
            Command::instantiate_async(&mut self.store, &component, &WASM_CONTEXT.linker).await?;
        command.wasi_cli_run().call_run(&mut self.store).await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test() {
        use std::path::Path;
        use wasmtime_wasi::p2::pipe::MemoryOutputPipe;

        let path = Path::new("../../target/wasm32-wasip2/debug/hello_world.wasm");
        let stdout = MemoryOutputPipe::new(1024);
        let wasi_ctx = wasmtime_wasi::WasiCtxBuilder::new()
            .stdout(stdout.clone())
            .build();
        let mut component_runner = ComponentRunner::new(wasi_ctx);
        component_runner
            .run_component_from_file(path)
            .await
            .unwrap();

        let actual: String = String::from_utf8_lossy(&stdout.contents()).into();
        assert_eq!(actual, "Hello, world!\n");
    }
}
