use crate::traits::MapType;
use crate::types::Void;

/// Maps a type to itself.
///
/// See [`MapType`](https://contextgeneric.dev/docs/reference/traits/type-level/map_type).
pub struct IsPresent;

impl MapType for IsPresent {
    type Map<T> = T;
}

/// Maps a type to `()`.
///
/// See [`MapType`](https://contextgeneric.dev/docs/reference/traits/type-level/map_type).
pub struct IsNothing;

impl MapType for IsNothing {
    type Map<T> = ();
}

/// Maps a type to [`Void`].
///
/// See [`MapType`](https://contextgeneric.dev/docs/reference/traits/type-level/map_type).
pub struct IsVoid;

impl MapType for IsVoid {
    type Map<T> = Void;
}

/// Maps a type to `Option<T>`.
///
/// See [`MapType`](https://contextgeneric.dev/docs/reference/traits/type-level/map_type).
pub struct IsOptional;

impl MapType for IsOptional {
    type Map<T> = Option<T>;
}
