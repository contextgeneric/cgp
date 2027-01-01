use core::marker::PhantomData;

/// The trait for reading a field value by value through a getter provider.
///
/// See [`ValueGetter`](https://contextgeneric.dev/docs/reference/traits/field-access/value_getter).
pub trait ValueGetter<Context, Tag> {
    /// The value type.
    type Value;

    /// Reads the value.
    fn get_value(context: &Context, _tag: PhantomData<Tag>) -> Self::Value;
}
