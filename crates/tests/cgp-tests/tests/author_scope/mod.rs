//! One unit test per file. Each file puts the macros into a scope whose names differ from the usual
//! ones, such as a module without Rust's prelude.

pub mod dispatched_type_names;
pub mod module_type_names;
pub mod own_names;
pub mod type_key_globs;
pub mod type_key_names;
pub mod without_prelude;
