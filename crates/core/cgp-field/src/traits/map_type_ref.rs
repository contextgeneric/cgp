/// The marker trait deciding how a borrowed extractor holds each payload at a lifetime: by a shared
/// or by a mutable reference.
///
/// See [`MapTypeRef`](https://contextgeneric.dev/docs/reference/traits/type-level/map_type_ref).
pub trait MapTypeRef {
    /// The mapped borrowed type.
    type Map<'a, T: 'a>: 'a;
}
