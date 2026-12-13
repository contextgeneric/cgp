use syn::parse::{Parse, ParseStream};
use syn::token::{As, Eq, Lt};
use syn::{AngleBracketedGenericArguments, GenericArgument, Ident, Type};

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
    /// same name over the import's context and arguments.
    pub open: bool,
    /// The open name's own arguments, as `V` in `open Tagged<V>`, which open one instance of a
    /// generic associated type; only an open import takes them.
    pub args: Option<AngleBracketedGenericArguments>,
}

impl UseTypeIdent {
    /// The name the type is written as.
    pub fn alias_ident(&self) -> &Ident {
        self.as_alias.as_ref().unwrap_or(&self.type_ident)
    }

    /// The type arguments among the open name's own arguments, which grounding resolves.
    pub fn arg_types(&self) -> impl Iterator<Item = &Type> {
        self.args
            .iter()
            .flat_map(|args| &args.args)
            .filter_map(|arg| match arg {
                GenericArgument::Type(ty) => Some(ty),
                _ => None,
            })
    }

    /// [`Self::arg_types`] by mutable reference, for the grounding pass.
    pub fn arg_types_mut(&mut self) -> impl Iterator<Item = &mut Type> {
        self.args
            .iter_mut()
            .flat_map(|args| &mut args.args)
            .filter_map(|arg| match arg {
                GenericArgument::Type(ty) => Some(ty),
                _ => None,
            })
    }
}

impl Parse for UseTypeIdent {
    /// Parses `[open] Name[<Args>] [as Alias] [= Type]`, where only an open import takes `<Args>`.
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

        let args = if input.peek(Lt) {
            if !open {
                return Err(syn::Error::new_spanned(
                    &type_ident,
                    "a plain import cannot name a generic associated type; open it, as \
                     `{open Name<Args>}`, or name it by hand, as `<Self as Trait>::Name<Args>`",
                ));
            }

            let args: AngleBracketedGenericArguments = input.parse()?;

            // A module type's alias takes type and const arguments alone: the module rejects a
            // public type with a lifetime parameter, and an alias has no associated items to bind.
            if let Some(arg) = args
                .args
                .iter()
                .find(|arg| !matches!(arg, GenericArgument::Type(_) | GenericArgument::Const(_)))
            {
                return Err(syn::Error::new_spanned(
                    arg,
                    "an open import takes type and const arguments only, since a module type has \
                     no lifetime parameters and its alias no associated items",
                ));
            }

            Some(args)
        } else {
            None
        };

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
            args,
        })
    }
}
