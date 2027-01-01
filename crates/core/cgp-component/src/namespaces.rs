/// The built-in namespace, which a context joins with `namespace DefaultNamespace;` in
/// `delegate_components!`.
///
/// `Self` is a key, such as a component's marker, and `Components` is the table that the lookup
/// runs against. `#[prefix]` registers the route of a component. See
/// [`DefaultNamespace`](https://contextgeneric.dev/docs/reference/traits/namespace/default_namespace).
pub trait DefaultNamespace<Components> {
    /// The provider that the key leads to.
    type Delegate;
}

/// The table of the default providers that a component has for single types.
///
/// `Self` is the type, `Component` is the marker, and `Components` is the table that the lookup
/// runs against. `#[default_impl]` registers a provider, and a `for` loop in
/// `delegate_components!` reads the table. See
/// [`DefaultImpls1`](https://contextgeneric.dev/docs/reference/traits/namespace/default_impls1).
pub trait DefaultImpls1<Component, Components> {
    /// The default provider for the type.
    type Delegate;
}

/// The table of the default providers that a component has for pairs of types.
///
/// `Self` is the first type, `T2` is the second, `Component` is the marker, and `Components` is
/// the table that the lookup runs against. `#[default_impl]` registers a provider, and a `for`
/// loop in `delegate_components!` reads the table. See
/// [`DefaultImpls2`](https://contextgeneric.dev/docs/reference/traits/namespace/default_impls2).
pub trait DefaultImpls2<Component, T2, Components> {
    /// The default provider for the pair.
    type Delegate;
}
