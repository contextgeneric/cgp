use crate::exports::HasErrorType;
use crate::parse_internal;
use crate::types::attributes::UseTypeAttribute;

/// The `#[use_type(HasErrorType.Error)]` import that `#[handle_error]` adds to an item.
pub fn use_error_type_attribute() -> syn::Result<UseTypeAttribute> {
    let context_type = parse_internal! { Self };
    let trait_path = parse_internal! { #HasErrorType };
    let type_ident = parse_internal! { Error };

    Ok(UseTypeAttribute {
        context_type,
        trait_path,
        type_idents: vec![type_ident],
    })
}
