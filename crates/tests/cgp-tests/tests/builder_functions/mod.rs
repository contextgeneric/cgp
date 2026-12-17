//! One unit test per file. Each file is self-contained: it defines its own records, source
//! functions, and wiring at module scope.

// Each kind of builder step, with its expansion snapshot.
pub mod field_step;
pub mod initializer_step;
pub mod module_step;
pub mod record_step;

// The source function forms: sync and async, plain and `Result`, and `&mut self`.
pub mod function_forms;

// The source shapes of the design's corner cases: generic sources, tuple and raw field names,
// pattern arguments, record initializers, and `#[handle_error]` sources.
pub mod source_shapes;
