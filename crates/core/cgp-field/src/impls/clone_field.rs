use core::marker::PhantomData;

use cgp_component::UseContext;

use crate::traits::{FieldGetter, ValueGetter};

/// Reads a field value by cloning it through an inner getter.
///
/// See [`CloneField`](https://contextgeneric.dev/docs/reference/providers/clone_field).
pub struct CloneField<Getter = UseContext>(pub PhantomData<Getter>);

impl<Context, Tag, Getter, Value> ValueGetter<Context, Tag> for CloneField<Getter>
where
    Getter: FieldGetter<Context, Tag, Value = Value>,
    Value: Clone,
{
    type Value = Value;

    fn get_value(context: &Context, tag: PhantomData<Tag>) -> Value {
        Getter::get_field(context, tag).clone()
    }
}
