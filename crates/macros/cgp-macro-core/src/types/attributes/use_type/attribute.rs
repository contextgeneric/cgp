use syn::parse::{Parse, ParseStream};
use syn::token::{Brace, Comma, Dot, In};
use syn::{
    AngleBracketedGenericArguments, GenericArgument, Ident, Path, PathArguments, PathSegment,
    Token, Type,
};

use crate::parse_internal;
use crate::types::attributes::UseTypeIdent;
use crate::types::ident::{PathWithTypeArgs, TypeArg};

/// One `#[use_type(...)]` import spec: the owning trait path, one or more
/// associated types to import from it, and a rewrite target (`Self`, or a named
/// type set by a trailing `in Context`).
#[derive(Clone)]
pub struct UseTypeAttribute {
    /// The context the types are projected against.
    pub context_type: Type,
    /// The owning trait's path.
    pub trait_path: PathWithTypeArgs,
    /// The imported associated types.
    pub type_idents: Vec<UseTypeIdent>,
}

impl UseTypeAttribute {
    /// The type positions in this spec that *grounding* resolves: the context the imported types
    /// are projected against, the generic arguments of the owning trait path, and an open import's
    /// own type arguments.
    ///
    /// Each position ends up inside an emitted path, `<Context as Trait<Args…>>::Assoc<Own…>` or
    /// the open import's alias, so an alias left bare in one is an identifier that resolves to
    /// nothing. Naming the set once — rather than at each of the three places that walk it — is
    /// what keeps the grounding pass, the emitted bounds, and the cycle check in agreement about
    /// what grounding reaches.
    pub fn groundable_types(&self) -> impl Iterator<Item = &Type> {
        core::iter::once(&self.context_type)
            .chain(
                self.trait_path
                    .type_args
                    .args
                    .iter()
                    .filter_map(|arg| match arg {
                        TypeArg::Type(ty) => Some(ty),
                        // A lifetime or const argument can never name an abstract type.
                        TypeArg::Lifetime(_) | TypeArg::Const(_) => None,
                    }),
            )
            .chain(self.type_idents.iter().flat_map(UseTypeIdent::arg_types))
    }

    /// [`Self::groundable_types`] by mutable reference, for the grounding pass.
    /// The type positions grounding resolves, mutably.
    pub fn groundable_types_mut(&mut self) -> impl Iterator<Item = &mut Type> {
        core::iter::once(&mut self.context_type)
            .chain(
                self.trait_path
                    .type_args
                    .args
                    .iter_mut()
                    .filter_map(|arg| match arg {
                        TypeArg::Type(ty) => Some(ty),
                        TypeArg::Lifetime(_) | TypeArg::Const(_) => None,
                    }),
            )
            .chain(
                self.type_idents
                    .iter_mut()
                    .flat_map(UseTypeIdent::arg_types_mut),
            )
    }

    /// Resolves an alias to the type it imports, with an open import's own arguments, as
    /// `Tagged<V>` for `{open Tagged<V> as Bytes}`.
    pub fn replace_ident(&self, ident: &Ident) -> Option<PathSegment> {
        for type_ident in &self.type_idents {
            if type_ident.alias_ident() == ident {
                let mut new_ident = type_ident.type_ident.clone();
                new_ident.set_span(ident.span());
                let arguments = match &type_ident.args {
                    Some(args) => PathArguments::AngleBracketed(AngleBracketedGenericArguments {
                        colon2_token: None,
                        lt_token: Default::default(),
                        args: args.args.iter().map(TypeArg::to_generic_argument).collect(),
                        gt_token: Default::default(),
                    }),
                    None => PathArguments::None,
                };
                return Some(PathSegment {
                    ident: new_ident,
                    arguments,
                });
            }
        }

        None
    }

    /// The path of the module's alias that an `open` import pins its type to: the trait's path with
    /// its last segment replaced by the type's own name, and for arguments the trait path's
    /// lifetimes, then the spec's context, then the trait path's type and const arguments, then the
    /// open name's own arguments, so `ledger::Transfers.{open Amount as Money}` gives
    /// `ledger::Amount<Self>`, `Tags<u8>.{open Tagged<V>}` gives `Tagged<Self, u8, V>`, and
    /// `Tags<'a, u8, 3>.{open Tag}` gives `Tag<'a, Self, u8, 3>`.
    ///
    /// With `turbofish`, the arguments take the expression form, `ledger::Amount::<Self>`, which a
    /// struct expression, a pattern, and a variant path need.
    ///
    /// The arguments follow the order of a module type's alias: the module's lifetimes, its
    /// context, every type and const `#[generics]` parameter, then its own parameters. A trait
    /// argument the import leaves to its default is therefore missing, which the alias fills only
    /// for a type without type or const parameters of its own.
    ///
    /// Postcondition: the result has the trait path's segments, without the last one's arguments,
    /// with the last ident replaced by `type_ident.type_ident`, whatever its `as` alias, and for
    /// arguments each `TypeArg::Lifetime` of the trait path in order, then the spec's
    /// `context_type`, as given, then each `TypeArg::Type` and `TypeArg::Const` of the trait path
    /// in order, then each of `type_ident.args` in order.
    pub fn open_alias_path(&self, type_ident: &UseTypeIdent, turbofish: bool) -> Path {
        let mut path = self.trait_path.path.clone();
        let last = path
            .segments
            .last_mut()
            .expect("a trait path has at least one segment");

        let trait_args = &self.trait_path.type_args.args;
        let (lifetimes, others): (Vec<&TypeArg>, Vec<&TypeArg>) = trait_args
            .iter()
            .partition(|arg| matches!(arg, TypeArg::Lifetime(_)));

        let mut args = syn::punctuated::Punctuated::new();
        args.extend(lifetimes.into_iter().map(TypeArg::to_generic_argument));
        args.push(GenericArgument::Type(self.context_type.clone()));
        args.extend(others.into_iter().map(TypeArg::to_generic_argument));

        for arg in type_ident.args.iter().flat_map(|own| &own.args) {
            args.push(arg.to_generic_argument());
        }

        last.ident = type_ident.type_ident.clone();
        last.arguments = PathArguments::AngleBracketed(AngleBracketedGenericArguments {
            colon2_token: turbofish.then(<Token![::]>::default),
            lt_token: Default::default(),
            args,
            gt_token: Default::default(),
        });

        path
    }
}

impl Parse for UseTypeAttribute {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        // A `.` (not `::`) separates the trait from the associated type. This
        // keeps the trait unambiguous even when it is a full path such as
        // `foo::bar::HasScalarType`: `::` stays inside the path, and the trailing
        // `.` marks where the associated type begins.
        let trait_path: PathWithTypeArgs = input.parse()?;

        let _: Dot = input.parse()?;

        let type_idents: Vec<UseTypeIdent> = if input.peek(Brace) {
            let content;
            syn::braced!(content in input);
            content
                .parse_terminated(UseTypeIdent::parse, Comma)?
                .into_iter()
                .collect()
        } else {
            vec![input.parse()?]
        };

        // An optional `in Context` suffix sets the rewrite target to a named
        // type; `in` is a reserved keyword, so it can never be confused with a
        // trait, type, or associated-type name and reads as a clean delimiter.
        // Without the suffix, the target defaults to `Self`.
        let context_type: Type = if input.peek(In) {
            let _: In = input.parse()?;
            let context: PathWithTypeArgs = input.parse()?;
            context.into()
        } else {
            parse_internal! { Self }
        };

        Ok(Self {
            context_type,
            trait_path,
            type_idents,
        })
    }
}
