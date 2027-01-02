//! One case per file. Each file is self-contained: it defines its own component, enums, providers,
//! and context, so the wiring of one case never leaks into another.

pub mod caller_location;
pub mod concerns;
pub mod expansion;
pub mod generic_enum;
pub mod handler_traits;
pub mod inner_providers;
pub mod lifetime_parameter;
pub mod macro_marked_type;
pub mod marked_forms;
pub mod marked_lifetimes;
pub mod mixed_bounds;
pub mod ported;
pub mod receiver_concerns;
pub mod receiver_forms;
pub mod receiver_imports;
pub mod receiver_shapes;
pub mod trait_shapes;
pub mod unsized_types;
pub mod variant_position;
pub mod walk_lifetimes;
pub mod with_dyn;
