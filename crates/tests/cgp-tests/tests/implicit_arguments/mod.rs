//! One unit test per file, each self-contained at module scope.

// `#[cgp_fn]` expansion snapshots (this concept owns them): how `#[implicit]`
// arguments become `HasField` or getter bounds and field reads.
pub mod borrowed_context_fields;
pub mod cgp_fn_calling_fn;
pub mod cgp_fn_custom_trait_name;
pub mod cgp_fn_greet;
pub mod cgp_fn_mref;
pub mod cgp_fn_multi_and_use_type;
pub mod cgp_fn_mut_slice;
pub mod cgp_fn_mutable;
pub mod cgp_fn_option_mut;
pub mod cgp_fn_option_mut_str;
pub mod cgp_fn_option_str;
pub mod cgp_fn_owned_tuple;
pub mod cgp_fn_pattern_arguments;
pub mod cgp_fn_slice;

// `#[implicit]` arguments inside `#[cgp_impl]` providers, and the implicit
// context parameter.
pub mod cgp_fn_mut_self_immutable;
pub mod cgp_impl_implicit;
pub mod cgp_impl_implicit_generic;
pub mod implicit_context;

// Where a user's doc comment lands: on the method, with a generated line on the trait.
pub mod doc_comment_on_cgp_fn;
// The gap-filling half: a function with no doc leaves the method with a generated line.
pub mod doc_comment_on_cgp_fn_without_doc;

pub mod str_field_probe;

// `#[cgp_impl]` reads a `&str` and an `Option<&str>` implicit the same way
// `#[cgp_fn]` does, and the runtime test covers the three field types.
pub mod cgp_impl_implicit_option_str;
pub mod cgp_impl_implicit_str;
pub mod cgp_impl_implicit_str_fields;

// Bare owned reads copy through `CopyField`, including under `&mut self`, with a
// generic provider that needs no `Copy` bound and a custom `Clone` impl ignored.
pub mod cgp_fn_mut_self_owned;
pub mod cgp_impl_implicit_generic_no_copy;
pub mod owned_copy;
pub mod owned_copy_clone_concern;

// Getter arguments on `#[implicit]`: owned and borrowed forms, named and nested
// paths, a `#[cgp_impl]` with de-duplicated predicates, and the new getter snapshots.
pub mod cgp_fn_implicit_borrow;
pub mod cgp_fn_implicit_getter;
pub mod cgp_impl_implicit_getters;
pub mod implicit_getter_owned;
pub mod implicit_getter_paths;

// Sources on `#[implicit(in foo)]`: a field read from an earlier argument.
pub mod source_beside_context;
pub mod source_examples;
pub mod source_reads;
pub mod source_types;

// The expansions of sources: a chain, a getter with a source, a function without `self`, and a
// `#[cgp_impl]` whose methods read one field from two arguments.
pub mod cgp_fn_source_chain;
pub mod cgp_fn_source_getter;
pub mod cgp_fn_source_without_self;
pub mod cgp_impl_sources;

// A function named with a raw identifier.
pub mod raw_function_name;

// Types written through a fragment, in parentheses, or by a path.
pub mod type_spelling;
