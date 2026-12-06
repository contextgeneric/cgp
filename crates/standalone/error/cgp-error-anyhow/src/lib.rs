#![doc = include_str!("../README.md")]
#![no_std]
#![warn(missing_docs)]

extern crate alloc;

mod impls;

pub use anyhow::Error;
pub use impls::{
    AnyhowArguments, DebugAnyhowError, DisplayAnyhowError, RaiseAnyhowError, UseAnyhowError,
};
