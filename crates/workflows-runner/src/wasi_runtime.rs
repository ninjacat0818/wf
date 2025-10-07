#[cfg(feature = "wasmtime")]
pub mod runtime_wasmtime;

#[cfg(feature = "wasmtime")]
pub use runtime_wasmtime::ComponentRunner;
