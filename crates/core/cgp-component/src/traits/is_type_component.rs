/// Marks the key of an abstract type, which a `type` statement in a wiring table binds.
///
/// `#[cgp_type]` implements it for each key that it generates. A component whose provider trait
/// has a hand-written impl for `UseType` may implement it too.
///
/// Property: for every `K: IsTypeComponent` and every `T` that meets the bound of the abstract
/// type, `UseType<T>` provides `K`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not the key of an abstract type",
    label = "expected a key that `#[cgp_type]` generates"
)]
pub trait IsTypeComponent {}
