use core::marker::PhantomData;

use cgp_field::impls::{IsNothing, IsOptional};
use cgp_field::traits::{
    BuildField, FinalizeBuild, HasFields, PartialData, StaticString, UpdateField,
};
use cgp_field::types::{Cons, Field, Nil};

use super::MissingField;

/// End an optional build at run time: the concrete struct if every field holds a value, or the
/// first missing field as an Err.
///
/// See
/// [`FinalizeOptional`](https://contextgeneric.dev/docs/reference/traits/optional/finalize_optional).
pub trait FinalizeOptional: PartialData {
    /// Finalizes the builder.
    ///
    /// Postcondition: the result is `Err` exactly when a field is unset, and names the first unset
    /// field in the order of the declaration.
    fn finalize_optional(self) -> Result<Self::Target, MissingField>;
}

impl<ContextA, ContextB, Target> FinalizeOptional for ContextA
where
    ContextA: PartialData<Target = Target>,
    Target: HasFields,
    Target::Fields: FinalizeOptionalImpl<ContextA, Output = ContextB>,
    ContextB: FinalizeBuild<Target = Target>,
{
    fn finalize_optional(self) -> Result<Self::Target, MissingField> {
        let context = Target::Fields::finalize_optional(self)?;
        Ok(context.finalize_build())
    }
}

trait FinalizeOptionalImpl<Context> {
    type Output;

    fn finalize_optional(context: Context) -> Result<Self::Output, MissingField>;
}

impl<Tag, Value, Rest, ContextA, ContextB, ContextC> FinalizeOptionalImpl<ContextA>
    for Cons<Field<Tag, Value>, Rest>
where
    ContextA: UpdateField<Tag, IsNothing, Mapper = IsOptional, Value = Value, Output = ContextB>,
    ContextB: BuildField<Tag, Value = Value, Output = ContextC>,
    Rest: FinalizeOptionalImpl<ContextC>,
    Tag: StaticString,
{
    type Output = Rest::Output;

    fn finalize_optional(context: ContextA) -> Result<Self::Output, MissingField> {
        let (m_value, context) = context.update_field(PhantomData, ());

        let value = m_value.ok_or(MissingField { name: Tag::VALUE })?;
        let context = context.build_field(PhantomData, value);

        Rest::finalize_optional(context)
    }
}

impl<Context> FinalizeOptionalImpl<Context> for Nil {
    type Output = Context;

    fn finalize_optional(context: Context) -> Result<Self::Output, MissingField> {
        Ok(context)
    }
}
