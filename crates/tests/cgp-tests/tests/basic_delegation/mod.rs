//! One unit test per file. Each file is self-contained: it defines its own
//! components, providers, and context types at module scope so that the
//! type-level wiring of one test never leaks into another.

// The macro-expansion snapshots that this concept owns: the canonical
// `#[cgp_component]`, `#[cgp_impl]`, and `delegate_components!` output.
pub mod component_assoc_const;
pub mod component_macro;
pub mod delegate_array_key;
pub mod delegate_components_macro;
pub mod delegate_generic_table;
pub mod provider_component_override;
pub mod provider_macro;
pub mod provider_trait_path;

// Behavioral wiring: a consumer trait becomes usable once its component is wired.
pub mod consumer_delegate_generic;
pub mod consumer_delegate_getter;
pub mod default_method_mut_parameter;
pub mod default_methods;
pub mod impl_self;
pub mod owned_receiver;
pub mod self_in_macro;
pub mod self_in_nested_item;
pub mod self_local_assoc_const;
pub mod self_local_assoc_const_scope;
pub mod self_local_assoc_type;
pub mod self_path_for_each_context;

// `delegate_components!` shape variants (compile-time checks only).
pub mod delegate_generic_nested_value;
pub mod delegate_nested_use_delegate;
pub mod delegate_new_array_key;
pub mod delegate_new_generic_struct;
pub mod delegate_new_struct;

// Where a user's doc comment lands: copied onto the derived items, with a generated
// line on the marker struct, or on the struct that a table declares.
pub mod doc_comment_on_cgp_component;
pub mod doc_comment_on_new_table;
pub mod provider_trait_doc_hidden;

// A context parameter whose name an argument or a variable has too.
pub mod context_argument_name;

// Methods that share their names with those of other traits in scope.
pub mod forwarding_call_ambiguous_name;
