use syn::parse::{Parse, ParseStream};
use syn::token::{As, Eq, Lt};
use syn::{Ident, Type};

/// One imported abstract type, with its optional alias, its equality, and whether it is open.
#[derive(Clone)]
pub struct UseTypeIdent {
    /// The type's name.
    pub type_ident: Ident,
    /// The `as` alias, when given.
    pub as_alias: Option<Ident>,
    /// The `= Type` equality, when given.
    pub equals: Option<Type>,
    /// Whether the import is written `open Name`, which pins the type to the module's alias of the
    /// same name over the import's context.
    pub open: bool,
}

impl UseTypeIdent {
    /// The name the type is written as.
    pub fn alias_ident(&self) -> &Ident {
        self.as_alias.as_ref().unwrap_or(&self.type_ident)
    }
}

impl Parse for UseTypeIdent {
    /// Parses `[open] Name [as Alias] [= Type]`.
    ///
    /// `open` is not a Rust keyword, so it is read as a contextual keyword: an identifier `open`
    /// followed by another identifier. A type named `open`, as in `{open}` or `{open as Alias}`,
    /// therefore stays a plain import.
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let open = input.peek(Ident) && input.peek2(Ident) && {
            let fork = input.fork();
            fork.parse::<Ident>()? == "open"
        };

        if open {
            let _: Ident = input.parse()?;
        }

        let type_ident: Ident = input.parse()?;

        if open && input.peek(Lt) {
            return Err(syn::Error::new_spanned(
                &type_ident,
                "an open import cannot name a generic associated type; name it by hand, as \
                 `<Self as Trait>::Name<Args>`",
            ));
        }

        let as_alias = if input.peek(As) {
            let _: As = input.parse()?;
            Some(input.parse()?)
        } else {
            None
        };

        let equals: Option<Type> = if input.peek(Eq) {
            let _: Eq = input.parse()?;
            Some(input.parse()?)
        } else {
            None
        };

        if open && let Some(equals) = &equals {
            return Err(syn::Error::new_spanned(
                equals,
                "an open import pins the type to the module's alias; remove the `= ...`",
            ));
        }

        Ok(Self {
            type_ident,
            as_alias,
            equals,
            open,
        })
    }
}
