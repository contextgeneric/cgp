//! One case per file. Each file is self-contained: it defines its own component, values, providers,
//! and context, so the wiring of one case never leaks into another.

pub mod associated_types;
pub mod async_methods;
pub mod borrowed_outputs;
pub mod bounds;
pub mod combined_traits;
pub mod context_without_wiring;
pub mod dispatch;
pub mod exclusive_borrows;
pub mod expansion;
pub mod handler_traits;
pub mod method_names;
pub mod several_methods;
pub mod with_other_attributes;
