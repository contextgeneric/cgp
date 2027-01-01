//! One unit test per file. Each file is self-contained: it declares its own abstract types,
//! modules, and contexts, so the wiring of one test never leaks into another.
//!
//! The `expand_*` files own the canonical `#[cgp_module]` expansion snapshots, one per scenario.

// The inner item and alias of a struct over two abstract types, a plain struct, and a type alias.
pub mod expand_types;

// An implicit argument of a module type and `#[bounds]`: the impl predicates name the alias.
pub mod expand_predicates;

// A public and a private function that call each other: the private trait and its impl.
pub mod expand_private_functions;

// A private and a `pub` module: the re-export's visibility and its `allow`.
pub mod expand_emission;

// A generic module: every type takes the context and every module generic, and `Self` the context.
pub mod expand_module_generics;

// A module with lifetime and const generics: the lifetime leads, the const keeps its type.
pub mod expand_lifetime_const_generics;

// The design's `transfers` module run end to end, with a raise through `#[handle_error]`.
pub mod transfers;

// Derives on module types bound the abstract types, not the context.
pub mod derives;

// Private and restricted parts of a type in the inner module.
pub mod inner_visibility;

// Two public modules in one parent, and impls by hand on their types.
pub mod several_in_one_parent;

// Consumers of an opaque module type, through builders, getters, `#[bounds]`, and own bounds.
pub mod plain_consumers;

// A module type with its own type parameter, as a generic associated type.
pub mod generic_types;

// A module of types alone, and a second module that imports its types.
pub mod types_only;

// `use` and `pub use` declarations in a module's body.
pub mod imports;

// `#[generics]` on a module and the module types that mention its parameters.
pub mod module_generics;

// A `#[generics]` parameter with a default.
pub mod generic_defaults;

// Lifetime and const `#[generics]`: the types and functions that use them, the user's outlives
// bound, every kind of type with the lifetime first, a lifetime's bound, and open imports by them.
pub mod lifetime_and_const_generics;

// Inner attributes, such as a `//!` comment, which stay inside the module.
pub mod inner_attributes;

// `Self` in a module type names the context, directly, through another type, and in a marker.
pub mod self_context;

// `#[handle_log]` on a module.
pub mod logging;

// `async fn` under `#[async_trait]`.
pub mod async_functions;

// Functions that recurse directly and through each other, in a generic module, over a recursive
// module type, and as `async fn`s through `Box::pin`.
pub mod recursion;

// A module type over an abstract type imported `in` another context.
pub mod foreign_imports;

// `#[cfg]` on a module type and on a function, on and off.
pub mod cfg_items;

// An attribute that names its trait through `super::`.
pub mod name_resolution;

// The near misses of the macro's rejections, which it accepts.
pub mod near_misses;

// Consumers of a named and a tuple struct through `{open …}`, beside a context field of the alias.
pub mod open_structs;

// Consumers of an enum's struct, tuple, and unit variants through `{open …}`.
pub mod open_enums;

// A consumer of a type alias through `{open …}`.
pub mod open_aliases;
pub mod open_attributes;

// Open imports renamed, through a path, `in` another context, and on `#[cgp_impl]`.
pub mod open_paths;

// An open import on `#[cgp_module]`, whose functions and types reach another module's struct.
pub mod open_in_modules;

// Open imports beside plain ones, of two contexts, on generic hosts, and in body forms.
pub mod open_forms;

// Open imports of a generic module's types, by the trait's arguments and by the type's own.
pub mod open_generic_modules;

// An open import of a hand-written trait's associated type that takes a lifetime.
pub mod open_hand_written;

// A private type that names `Self` needs `Self: Sized` on a signature that names it, not in a body.
pub mod private_self_types;

// `#[bounds]` that name a type the module imports.
pub mod bounds_on_imports;

// `#[implicit(in ...)]` sources: a module type, a `#[generics]` parameter, and two types with a
// field of one name.
pub mod implicit_sources;

// A module and a type named with raw identifiers.
pub mod raw_module_name;

// A module type named in each attribute of its module, and in the bound of a type's parameter.
pub mod module_types_in_attributes;
