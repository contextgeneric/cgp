use core::marker::PhantomData;

use cgp_component::WithProvider;

use crate::traits::{FieldGetter, HasField, HasFieldMut, MutFieldGetter};

/// The foundational field getter that borrows a field through `AsRef` or `AsMut` as a different
/// type, wired to a getter through the `WithFieldRef` alias.
///
/// See [`UseFieldRef`](https://contextgeneric.dev/docs/reference/providers/use_field_ref).
pub struct UseFieldRef<Tag, Value>(pub PhantomData<(Tag, Value)>);

/// The alias `WithProvider<UseFieldRef<Tag, Value>>`: a getter returning `&Value` reads a
/// field whose stored type implements `AsRef<Value>`.
///
/// See [`WithFieldRef`](https://contextgeneric.dev/docs/reference/providers/with_field_ref).
pub type WithFieldRef<Tag, Value> = WithProvider<UseFieldRef<Tag, Value>>;

impl<Context, OutTag, Tag, Value> FieldGetter<Context, OutTag> for UseFieldRef<Tag, Value>
where
    Context: HasField<Tag, Value: AsRef<Value>>,
    Tag: 'static,
{
    type Value = Value;

    fn get_field(context: &Context, _tag: PhantomData<OutTag>) -> &Value {
        context.get_field(PhantomData).as_ref()
    }
}

impl<Context, OutTag, Tag, Value> MutFieldGetter<Context, OutTag> for UseFieldRef<Tag, Value>
where
    Context: HasFieldMut<Tag, Value: AsRef<Value> + AsMut<Value>>,
    Tag: 'static,
{
    fn get_field_mut(context: &mut Context, _tag: PhantomData<OutTag>) -> &mut Value {
        context.get_field_mut(PhantomData).as_mut()
    }
}
