use cgp_macro_core::names::pascal_case_ident;
use syn::Ident;
use syn::ext::IdentExt;

/// The default name of a provider defined from a function: the function name in
/// PascalCase, so `magic_number` names `MagicNumber`. The name is spanned on the
/// function identifier it derives from, so an error on the generated struct, and
/// an editor's go-to-definition, both land on that identifier. A raw identifier
/// is unrawed first, so `r#type` yields `Type`.
pub fn derive_provider_ident(fn_ident: &Ident) -> Ident {
    pascal_case_ident(&fn_ident.unraw())
}
