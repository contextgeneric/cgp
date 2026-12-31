#![doc = include_str!("../README.md")]
#![no_std]
#![warn(missing_docs)]

mod traits;

pub use traits::{
    HasRuntime, HasRuntimeType, RuntimeGetter, RuntimeGetterComponent, RuntimeOf,
    RuntimeTypeProvider, RuntimeTypeProviderComponent, runtime_type_provider,
};
