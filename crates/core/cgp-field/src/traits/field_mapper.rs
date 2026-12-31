use core::marker::PhantomData;

use crate::traits::FieldGetter;

/// A blanket helper on every field getter that passes the borrowed field to a closure, so a getter
/// provider can read a field of a field without a lifetime bound, as `ChainGetters` does.
///
/// See [`FieldMapper`](https://contextgeneric.dev/docs/reference/traits/field-access/field_mapper).
pub trait FieldMapper<Context, Tag>: FieldGetter<Context, Tag> {
    /// Maps the field's value.
    fn map_field<T>(
        context: &Context,
        _tag: PhantomData<Tag>,
        mapper: impl for<'a> FnOnce(&'a Self::Value) -> &'a T,
    ) -> &T;
}

impl<Getter, Context, Tag> FieldMapper<Context, Tag> for Getter
where
    Getter: FieldGetter<Context, Tag> + 'static,
    Tag: 'static,
{
    fn map_field<T>(
        context: &Context,
        tag: PhantomData<Tag>,
        mapper: impl for<'a> FnOnce(&'a Self::Value) -> &'a T,
    ) -> &T {
        mapper(Getter::get_field(context, tag))
    }
}
