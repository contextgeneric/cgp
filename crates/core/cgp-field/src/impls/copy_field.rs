use core::marker::PhantomData;

use cgp_component::UseContext;

use crate::functions::copy_value;
use crate::traits::{FieldGetter, ValueGetter};

/// Reads a field value by copying it through an inner getter.
///
/// See [`CopyField`](https://contextgeneric.dev/docs/reference/providers/copy_field).
pub struct CopyField<Getter = UseContext>(pub PhantomData<Getter>);

impl<Context, Tag, Getter, Value> ValueGetter<Context, Tag> for CopyField<Getter>
where
    Getter: FieldGetter<Context, Tag, Value = Value>,
    Value: Copy,
{
    type Value = Value;

    fn get_value(context: &Context, tag: PhantomData<Tag>) -> Value {
        copy_value(Getter::get_field(context, tag))
    }
}
