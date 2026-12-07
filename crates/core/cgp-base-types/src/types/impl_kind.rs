/// The kind a kind trait, such as [`ErrorImplKind`](crate::traits::ErrorImplKind), gives a type
/// that implements the trait it asks about.
pub struct IsImplemented;

/// The kind a kind trait gives a type whose crate promises never to implement the trait it asks
/// about.
pub struct IsUnimplemented;
