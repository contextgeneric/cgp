use syn::Type;

/// The type inside any parentheses and invisible groups, as `dyn Foo + Send` in
/// `&(dyn Foo + Send)`. A `$t:ty` fragment of a `macro_rules!` macro arrives in an invisible group,
/// so a reader of a type's form goes through this function to treat it as the written type.
///
/// Postcondition: the result is neither a `Type::Paren` nor a `Type::Group`.
pub fn ungrouped(ty: &Type) -> &Type {
    match ty {
        Type::Paren(paren) => ungrouped(&paren.elem),
        Type::Group(group) => ungrouped(&group.elem),
        ty => ty,
    }
}
