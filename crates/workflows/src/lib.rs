#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(not(feature = "std"))]
extern crate alloc;

mod error;

mod job;
mod jobs;
mod step;
mod workflow;
mod workflows;

pub use error::{WorkflowsError as Error, WorkflowsResult as Result};

pub use job::*;
pub use jobs::*;
pub use step::*;
pub use workflow::*;
pub use workflows::*;
