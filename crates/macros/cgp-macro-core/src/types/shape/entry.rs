use core::slice;

use proc_macro2::Span;
use quote::format_ident;
use syn::spanned::Spanned;
use syn::{Fields, Ident, Member, Type};

use crate::types::field::{FieldName, Index, Symbol};

/// A field of a struct or a variant, with what a shape and a conversion need of it.
pub struct Entry {
    /// The type-level name: a `Symbol!` or an `Index`.
    pub tag: FieldName,
    /// The field's type.
    pub ty: Type,
    /// The name or the position, for an access, a pattern, and a constructor.
    pub member: Member,
    /// The reserved name that a pattern binds the field to, as `__field_0__`. The field's own name
    /// would be a constant in the pattern where the author's module has one of that name.
    pub binding: Ident,
    /// The narrowest tokens that the user wrote for the field: its name, or the whole tuple field.
    pub span: Span,
}

fn binding_ident(index: usize, span: Span) -> Ident {
    format_ident!("__field_{}__", index, span = span)
}

/// The entries of a list of fields.
///
/// Postcondition: the entries stand in the order of the declaration.
pub fn field_entries(fields: &Fields) -> Vec<Entry> {
    fields
        .iter()
        .enumerate()
        .map(|(index, field)| match &field.ident {
            Some(ident) => Entry {
                tag: Symbol::from_ident(ident.clone()).into(),
                ty: field.ty.clone(),
                member: Member::Named(ident.clone()),
                binding: binding_ident(index, ident.span()),
                span: ident.span(),
            },
            None => {
                let span = field.span();

                Entry {
                    tag: Index { index, span }.into(),
                    ty: field.ty.clone(),
                    member: Member::Unnamed(syn::Index {
                        index: index as u32,
                        span,
                    }),
                    binding: binding_ident(index, span),
                    span,
                }
            }
        })
        .collect()
}

/// What a struct or a variant holds, as its shape describes it.
#[allow(clippy::large_enum_variant)]
pub enum Payload {
    /// The one unnamed field of a variant, whose type stands for the whole payload.
    Bare(Entry),
    /// A list of fields, empty for a unit.
    List(Vec<Entry>),
}

impl Payload {
    /// The payload of a struct.
    ///
    /// Postcondition: the result is a `List` for any fields, so a walk over the fields never takes
    /// the type of a single field for the list.
    pub fn of_struct(fields: &Fields) -> Self {
        Self::List(field_entries(fields))
    }

    /// The payload of a variant. One unnamed field stands for the whole payload, which a
    /// construction or an extraction of the variant hands over as one value.
    ///
    /// Postcondition: the result is `Bare` exactly for one unnamed field.
    pub fn of_variant(fields: &Fields) -> Self {
        let mut entries = field_entries(fields);

        match (fields, entries.pop()) {
            (Fields::Unnamed(_), Some(entry)) if entries.is_empty() => Self::Bare(entry),
            (_, last) => {
                entries.extend(last);
                Self::List(entries)
            }
        }
    }

    /// The entries, one for a bare payload.
    pub fn entries(&self) -> &[Entry] {
        match self {
            Self::Bare(entry) => slice::from_ref(entry),
            Self::List(entries) => entries,
        }
    }
}
