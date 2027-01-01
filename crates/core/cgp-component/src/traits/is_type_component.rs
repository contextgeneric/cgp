use core::marker::PhantomData;

/// Marks the key of an abstract type, which a `type` statement in a wiring table binds.
///
/// `#[cgp_type]` implements it for each key that it generates. The key of a component whose
/// provider trait has a hand-written impl for `UseType` may implement it too.
///
/// Property: for every `K: IsTypeComponent` and every `T` that meets the bound of the abstract
/// type, `UseType<T>` provides `K`.
///
/// See [`IsTypeComponent`](https://contextgeneric.dev/docs/reference/traits/is_type_component).
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not the key of an abstract type",
    label = "expected a key that `#[cgp_type]` generates"
)]
pub trait IsTypeComponent {}

/// Holds the key `K` of an abstract type in the bound that a `type` statement generates.
///
/// The bound `TypeKey<K>: Sized` refuses every wrong key in the statement itself, because Rust
/// checks that each type in a bound is well formed. Rust does not check a plain
/// `K: IsTypeComponent` on an impl when `K` names a parameter of that impl.
///
/// See [`IsTypeComponent`](https://contextgeneric.dev/docs/reference/traits/is_type_component).
pub struct TypeKey<K: IsTypeComponent>(pub PhantomData<K>);
