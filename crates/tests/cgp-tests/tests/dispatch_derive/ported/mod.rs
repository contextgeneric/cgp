//! The cases of the `auto_dispatch` target, ported to `#[derive_dispatch]` with `#[dispatch]` on
//! the receiver, one per file of that target, with the same name, and `computer_by_name.rs`, whose
//! case that target no longer has. Each component wires the enum to `UseDispatch`, where
//! `#[cgp_auto_dispatch]` covers it by a blanket impl. A case whose shape the component form
//! handles differently says so in its opening comment. The payloads that `#[cgp_auto_dispatch]`
//! cannot serve, a foreign type and a fieldless variant's `Nil`, are in `receiver_forms.rs`.

pub mod types;

pub mod async_generics;
pub mod async_multi_args;
pub mod async_multi_args_owned_self;
pub mod async_multi_args_ref;
pub mod async_self_mut_only;
pub mod async_self_only;
pub mod async_self_ref_only;
pub mod computer_by_name;
pub mod consumer_traits_in_scope;
pub mod cross_module;
pub mod default_method;
pub mod elided_lifetimes;
pub mod generics;
pub mod method_name_in_scope;
pub mod multi_args;
pub mod multi_args_owned_self;
pub mod multi_args_ref;
pub mod multi_methods;
pub mod named_lifetimes;
pub mod raw_method_name;
pub mod self_mut_only;
pub mod self_only;
pub mod self_ref_only;
pub mod self_ref_return_explicit_ref;
pub mod self_ref_return_implicit_ref;
pub mod shape;
pub mod supertrait;
pub mod without_prelude;
