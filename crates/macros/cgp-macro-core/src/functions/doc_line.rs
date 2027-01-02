use syn::{Attribute, Meta, parse_quote};

/// Adds `doc` to `attrs` as a doc line that is a paragraph of its own, after the doc that `attrs`
/// has.
pub fn push_doc_line(attrs: &mut Vec<Attribute>, doc: &str) {
    // Only a `#[doc = "…"]` string needs separating; `#[doc(hidden)]` adds no text.
    if attrs
        .iter()
        .any(|attr| matches!(&attr.meta, Meta::NameValue(meta) if meta.path.is_ident("doc")))
    {
        attrs.push(parse_quote!(#[doc = ""]));
    }

    attrs.push(parse_quote!(#[doc = #doc]));
}
