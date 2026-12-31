//! One unit test per file. Each file is self-contained: it defines its own
//! components, getters, and context types at module scope so that the type-level
//! wiring of one test never leaks into another.

// `delegate_and_check_components!` snapshots (this concept owns the macro's
// expansion): the basic wire-and-check step, its generic-context form, the
// generic-parameter `#[check_params]` / array-key form, the per-key generic
// form whose key generics are threaded onto the derived check impl, and a
// `#[skip_check]` entry beside checked ones.
pub mod delegate_and_check_basic;
pub mod delegate_and_check_generic;
pub mod delegate_and_check_generic_key;
pub mod delegate_and_check_params;
pub mod delegate_and_check_skip;

// The checks of a `type Key = Type;` statement in `delegate_and_check_components!`.
pub mod delegate_and_check_type;
pub mod delegate_and_check_type_skip;

// `check_components!` snapshots (this concept owns the macro's expansion): the
// standalone check with `#[check_trait(...)]` overrides and per-entry parameter
// lists, the `#[check_providers(...)]` form, the generic-context/lifetime form, and
// the path-qualified-context form.
pub mod check_generic;
pub mod check_path_context;
pub mod check_providers;
pub mod check_providers_generic;
pub mod check_trait;
