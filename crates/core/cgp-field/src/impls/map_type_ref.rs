use crate::traits::MapTypeRef;

/// Maps a type to a shared reference.
///
/// See [`MapTypeRef`](https://contextgeneric.dev/docs/reference/traits/type-level/map_type_ref).
pub struct IsRef;

impl MapTypeRef for IsRef {
    type Map<'a, T: 'a> = &'a T;
}

/// Maps a type to a mutable reference.
///
/// See [`MapTypeRef`](https://contextgeneric.dev/docs/reference/traits/type-level/map_type_ref).
pub struct IsMut;

impl MapTypeRef for IsMut {
    type Map<'a, T: 'a> = &'a mut T;
}
