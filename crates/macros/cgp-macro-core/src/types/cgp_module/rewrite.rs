use std::collections::BTreeMap;

use syn::punctuated::Punctuated;
use syn::visit_mut::{self, VisitMut};
use syn::{
    Expr, ExprPath, ExprStruct, GenericArgument, GenericParam, Ident, Item, Lifetime, PatStruct,
    PatTupleStruct, Path, PathArguments, Type, TypePath, WherePredicate, parse_quote,
};

use crate::names::hidden_type_ident;
use crate::types::cgp_module::{
    CONTEXT_MENTION, HIDDEN_CONTEXT_PARAM, ModuleTypeKind, ModuleTypeNames,
};

/// Rewrites the module types in the body of a hidden item, an alias, or a type without parameters:
/// a struct or an enum with parameters becomes its hidden item over its parameters, as
/// `__Amount<Currency, Quantity>`, and an alias with parameters becomes its body, transitively.
/// A bare `Self`, which in a module type's body stands for the context, becomes `context`. A type
/// without parameters, and a path of two or more segments, stay as written.
pub struct RewriteInTypeDefs<'a> {
    /// The module's types.
    pub names: &'a ModuleTypeNames,
    /// The aliases being inlined, outermost first, so a recursive alias, which Rust rejects with
    /// `E0391`, is left for rustc to report instead of looping.
    pub expanding: Vec<Ident>,
    /// What a bare `Self` becomes: the hidden items' `__Context__`, or an alias's `Context`.
    pub context: Ident,
}

impl<'a> RewriteInTypeDefs<'a> {
    /// A rewrite over `names` for the hidden items, where `Self` becomes `__Context__`.
    pub fn new(names: &'a ModuleTypeNames) -> Self {
        Self {
            names,
            expanding: Vec::new(),
            context: Ident::new(HIDDEN_CONTEXT_PARAM, proc_macro2::Span::call_site()),
        }
    }

    /// This rewrite with `Self` becoming `context`, as an alias's body needs with `Context`.
    pub fn with_context(self, context: Ident) -> Self {
        Self { context, ..self }
    }

    /// A parameter as a hidden item's argument: `Self` as the context, any other as itself.
    fn param_arg(&self, param: &Ident) -> GenericArgument {
        if param == CONTEXT_MENTION {
            let context = &self.context;
            parse_quote!(#context)
        } else {
            parse_quote!(#param)
        }
    }
}

impl VisitMut for RewriteInTypeDefs<'_> {
    fn visit_type_mut(&mut self, ty: &mut Type) {
        if let Type::Path(TypePath { qself: None, path }) = ty
            && path.is_ident(CONTEXT_MENTION)
        {
            let context = &self.context;
            *ty = parse_quote!(#context);
            return;
        }

        let Some((ident, mut args)) = module_type_path(ty, self.names) else {
            visit_mut::visit_type_mut(self, ty);
            return;
        };

        for arg in args.iter_mut() {
            self.visit_generic_argument_mut(arg);
        }

        let name = &self.names.types[&ident];

        if name.has_hidden_item() {
            let hidden = hidden_type_ident(&ident);
            let params: Vec<GenericArgument> = name
                .params
                .iter()
                .map(|param| self.param_arg(param))
                .collect();
            let lifetimes: Vec<GenericArgument> = name.lifetime_args().collect();
            *ty = type_with_args(&hidden, insert_module_args(lifetimes, args, params));
            return;
        }

        if let ModuleTypeKind::Alias { generics, body } = &name.kind
            && name.has_params()
            && !self.expanding.contains(&ident)
        {
            let mut body = (**body).clone();
            substitute_own_params(&mut body, generics, &args);
            self.expanding.push(ident);
            self.visit_type_mut(&mut body);
            self.expanding.pop();
            *ty = body;
            return;
        }

        *ty = type_with_args(&ident, args);
    }
}

/// Rewrites the module types in one function, as the design's "Rewriting module types" lists:
///
/// - in a type position, a `pub` type becomes `Self::Amount`, a private type with parameters its
///   alias's form over `Self`, as `Mismatch<Self>` or `Mismatch<Self, T>`, and a private type
///   without parameters stays;
/// - in an expression or a pattern, a struct or an enum with parameters takes its hidden name, as
///   `__Amount { .. }`, whose parameters the compiler infers;
/// - an item nested in the body stays as written, since it cannot name `Self` (`E0401`).
///
/// Postcondition: outside nested items, no type position names a module type with parameters
/// bare, and no expression or pattern path starts with one.
pub struct RewriteInFunctions<'a> {
    /// The module's types.
    pub names: &'a ModuleTypeNames,
}

impl VisitMut for RewriteInFunctions<'_> {
    // Signatures, method `where` clauses, `let` annotations, turbofish arguments, closure
    // annotations, and implicit arguments' types all reach `visit_type_mut`.
    fn visit_type_mut(&mut self, ty: &mut Type) {
        let Some((ident, mut args)) = module_type_path(ty, self.names) else {
            visit_mut::visit_type_mut(self, ty);
            return;
        };

        for arg in args.iter_mut() {
            self.visit_generic_argument_mut(arg);
        }

        let name = &self.names.types[&ident];

        *ty = if name.public {
            let args = angle_bracketed(args);
            parse_quote!(Self::#ident #args)
        } else if name.has_params() {
            alias_over_self(self.names, &ident, args)
        } else {
            type_with_args(&ident, args)
        };
    }

    fn visit_expr_struct_mut(&mut self, expr: &mut ExprStruct) {
        if expr.qself.is_none() {
            rename_to_hidden(&mut expr.path, self.names);
        }
        visit_mut::visit_expr_struct_mut(self, expr);
    }

    // Also reached by a path pattern, such as `Outcome::Empty` in a `match` arm.
    fn visit_expr_path_mut(&mut self, expr: &mut ExprPath) {
        if expr.qself.is_none() {
            rename_to_hidden(&mut expr.path, self.names);
        }
        visit_mut::visit_expr_path_mut(self, expr);
    }

    fn visit_pat_struct_mut(&mut self, pat: &mut PatStruct) {
        if pat.qself.is_none() {
            rename_to_hidden(&mut pat.path, self.names);
        }
        visit_mut::visit_pat_struct_mut(self, pat);
    }

    fn visit_pat_tuple_struct_mut(&mut self, pat: &mut PatTupleStruct) {
        if pat.qself.is_none() {
            rename_to_hidden(&mut pat.path, self.names);
        }
        visit_mut::visit_pat_tuple_struct_mut(self, pat);
    }

    fn visit_item_mut(&mut self, _item: &mut Item) {
        // A nested item cannot name `Self` (`E0401`), so it cannot name a module type's
        // projection either; leave it as written.
    }
}

/// Rewrites a `where` predicate of the impls as the user wrote it, such as an `#[extend_where]`
/// predicate or a `#[bounds]` predicate: every module type with parameters becomes its alias over
/// `Self`, as `Amount<Self>` or, with a module generic, `Amount<Self, T>`, never `Self::Amount`,
/// which makes the impl depend on itself and overflows (`E0275`). A type without parameters stays
/// as written.
///
/// Postcondition: no bare module type with parameters remains in `predicate`, and every other type
/// is as written.
pub fn rewrite_impl_predicate(predicate: &mut WherePredicate, names: &ModuleTypeNames) {
    RewriteInImplPredicates { names }.visit_where_predicate_mut(predicate);
}

/// The visitor behind [`rewrite_impl_predicate`], for the other places a user writes an impl's
/// bound with bare names, such as a `#[uses]` or an `#[extend]` bound: every module type with
/// parameters becomes its alias over `Self`, and a type without parameters stays as written.
pub struct RewriteInImplPredicates<'a> {
    /// The module's types.
    pub names: &'a ModuleTypeNames,
}

impl VisitMut for RewriteInImplPredicates<'_> {
    fn visit_type_mut(&mut self, ty: &mut Type) {
        let Some((ident, mut args)) = module_type_path(ty, self.names) else {
            visit_mut::visit_type_mut(self, ty);
            return;
        };

        for arg in args.iter_mut() {
            self.visit_generic_argument_mut(arg);
        }

        *ty = module_type_in_impls(self.names, &ident, args);
    }
}

/// The module type `ident` with the reference's own arguments `args`, as the impls name it: its
/// alias over `Self` when it has parameters, as `Amount<Self>` or `Tagged<Self, u8>`, and the type
/// itself otherwise. The impls give each associated type this value.
///
/// Precondition: `names` holds `ident`.
pub fn module_type_in_impls(
    names: &ModuleTypeNames,
    ident: &Ident,
    args: Vec<GenericArgument>,
) -> Type {
    if names.types[ident].has_params() {
        alias_over_self(names, ident, args)
    } else {
        type_with_args(ident, args)
    }
}

/// Rewrites, in a `where` predicate of the impls, each projection of a `pub` module type on `Self`
/// that [`RewriteInFunctions`] wrote, as `Self::Amount` or `Self::Tagged<u8>`, into the type's
/// alias over `Self`, as `Amount<Self>`, or into the type itself when it has no parameters.
///
/// An implicit argument's `HasField` bound comes from the argument's type after the function
/// rewrite, so it names `Self::Amount`, which overflows (`E0275`) in the impl's predicates. Its
/// private types already read `Mismatch<Self>`, which this rewrite leaves as written.
///
/// Postcondition: no projection `Self::T` of a `pub` module type remains in `predicate`, and every
/// other type, bare module types included, is as written.
pub fn rewrite_self_projections(predicate: &mut WherePredicate, names: &ModuleTypeNames) {
    struct ToAlias<'a>(&'a ModuleTypeNames);

    impl VisitMut for ToAlias<'_> {
        fn visit_type_mut(&mut self, ty: &mut Type) {
            let Some((ident, mut args)) = self_projection(ty, self.0) else {
                visit_mut::visit_type_mut(self, ty);
                return;
            };

            for arg in args.iter_mut() {
                self.visit_generic_argument_mut(arg);
            }

            *ty = module_type_in_impls(self.0, &ident, args);
        }
    }

    ToAlias(names).visit_where_predicate_mut(predicate);
}

/// Qualifies each projection of a `pub` module type in a builder step's signature with the module
/// trait. [`RewriteInFunctions`] writes such a projection as `Self::Amount`, and this visitor
/// turns it into `<Self as Transfers>::Amount`. The step's trait declares only its own `Output`,
/// so an unqualified projection there would name a missing item.
///
/// Postcondition: no projection `Self::T` of a `pub` module type remains in what the visitor
/// visits, every other type is as written, and `qualified` is `true` once the visitor has
/// rewritten a projection.
pub struct QualifyModuleProjections<'a> {
    /// The module's types.
    pub names: &'a ModuleTypeNames,
    /// The module trait with its generics, as `Transfers` or `Transfers<T>`.
    pub module_trait: &'a Type,
    /// Whether a projection was rewritten.
    pub qualified: bool,
}

impl VisitMut for QualifyModuleProjections<'_> {
    fn visit_type_mut(&mut self, ty: &mut Type) {
        let Some((ident, mut args)) = self_projection(ty, self.names) else {
            visit_mut::visit_type_mut(self, ty);
            return;
        };

        for arg in args.iter_mut() {
            self.visit_generic_argument_mut(arg);
        }

        let module_trait = self.module_trait;
        let args = angle_bracketed(args);
        *ty = parse_quote!(<Self as #module_trait>::#ident #args);
        self.qualified = true;
    }
}

/// The name and arguments of an unqualified, single-segment type path that names a module type,
/// as `Amount` or `Tagged<u8>`.
fn module_type_path(ty: &Type, names: &ModuleTypeNames) -> Option<(Ident, Vec<GenericArgument>)> {
    let Type::Path(TypePath { qself: None, path }) = ty else {
        return None;
    };
    if path.leading_colon.is_some() || path.segments.len() != 1 {
        return None;
    }

    let segment = &path.segments[0];
    names.get(&segment.ident)?;
    let args = path_args(&segment.arguments)?;

    Some((segment.ident.clone(), args))
}

/// The name and arguments of a projection `Self::Name<args>` of a `pub` module type.
fn self_projection(ty: &Type, names: &ModuleTypeNames) -> Option<(Ident, Vec<GenericArgument>)> {
    let Type::Path(TypePath { qself: None, path }) = ty else {
        return None;
    };
    if path.leading_colon.is_some() || path.segments.len() != 2 {
        return None;
    }

    let (first, second) = (&path.segments[0], &path.segments[1]);
    if first.ident != "Self" || !first.arguments.is_none() {
        return None;
    }
    if !names.get(&second.ident)?.public {
        return None;
    }
    let args = path_args(&second.arguments)?;

    Some((second.ident.clone(), args))
}

/// A path segment's generic arguments, or `None` for parenthesized arguments.
fn path_args(arguments: &PathArguments) -> Option<Vec<GenericArgument>> {
    match arguments {
        PathArguments::None => Some(Vec::new()),
        PathArguments::AngleBracketed(args) => Some(args.args.iter().cloned().collect()),
        PathArguments::Parenthesized(_) => None,
    }
}

/// The alias of the module type `ident` over `Self`, as `Amount<Self>`, with the module's lifetimes
/// before the reference's own, every type and const module generic after `Self`, as
/// `Amount<'a, Self, T, N>`, and then the reference's own arguments, as its alias declares them.
///
/// Precondition: `ident` has parameters, so it captures and its alias takes `Context`.
fn alias_over_self(names: &ModuleTypeNames, ident: &Ident, args: Vec<GenericArgument>) -> Type {
    let context: GenericArgument = parse_quote!(Self);
    let inserted = core::iter::once(context).chain(
        names
            .module_generics_of(ident)
            .into_iter()
            .map(|param| parse_quote!(#param)),
    );
    let lifetimes: Vec<GenericArgument> = names.types[ident].lifetime_args().collect();
    type_with_args(ident, insert_module_args(lifetimes, args, inserted))
}

/// A reference's arguments `args` with the module's `lifetimes` before its own lifetimes and
/// `inserted` after them, in the order a hidden item and an alias declare their parameters.
///
/// Postcondition: the result is `lifetimes`, then the lifetimes of `args`, then `inserted`, then
/// the other members of `args`, each in its order.
fn insert_module_args(
    lifetimes: Vec<GenericArgument>,
    args: Vec<GenericArgument>,
    inserted: impl IntoIterator<Item = GenericArgument>,
) -> Vec<GenericArgument> {
    let (own_lifetimes, rest): (Vec<_>, Vec<_>) = args
        .into_iter()
        .partition(|arg| matches!(arg, GenericArgument::Lifetime(_)));

    lifetimes
        .into_iter()
        .chain(own_lifetimes)
        .chain(inserted)
        .chain(rest)
        .collect()
}

/// `<args>`, or nothing when `args` is empty.
fn angle_bracketed(args: Vec<GenericArgument>) -> PathArguments {
    if args.is_empty() {
        return PathArguments::None;
    }
    let args: Punctuated<GenericArgument, syn::Token![,]> = args.into_iter().collect();
    PathArguments::AngleBracketed(parse_quote!(<#args>))
}

/// The type `ident<args>`.
fn type_with_args(ident: &Ident, args: Vec<GenericArgument>) -> Type {
    let args = angle_bracketed(args);
    parse_quote!(#ident #args)
}

/// Renames a path's first segment to its hidden name when it names a struct or an enum with
/// parameters.
fn rename_to_hidden(path: &mut Path, names: &ModuleTypeNames) {
    if path.leading_colon.is_some() {
        return;
    }
    let Some(first) = path.segments.first_mut() else {
        return;
    };
    if names
        .get(&first.ident)
        .is_some_and(|name| name.has_hidden_item())
    {
        first.ident = hidden_type_ident(&first.ident);
    }
}

/// Replaces an alias's own parameters in its body with a reference's arguments, or with their
/// defaults where the reference gives none. The alias's lifetimes take the reference's lifetimes,
/// and its type and const parameters take the reference's other arguments, in order. A const
/// parameter takes its argument both in an expression, as `[u8; M]`, and in a type position, as
/// `Codes<M>`.
///
/// The reference's lifetimes are matched by position among its lifetimes, and its other arguments
/// by position among them, so `args` may hold the two kinds in any order. A const argument given to
/// a type parameter, which Rust rejects, reaches rustc as written.
///
/// Postcondition: every own lifetime, type, and const parameter of `generics` that the reference or
/// a default gives a value is replaced in `body` by that value, and every other name is unchanged.
fn substitute_own_params(body: &mut Type, generics: &syn::Generics, args: &[GenericArgument]) {
    let mut lifetime_args = args.iter().filter_map(|arg| match arg {
        GenericArgument::Lifetime(lifetime) => Some(lifetime.clone()),
        _ => None,
    });
    let mut other_args = args
        .iter()
        .filter(|arg| matches!(arg, GenericArgument::Type(_) | GenericArgument::Const(_)));

    let mut substitute = Substitute::default();
    for param in &generics.params {
        match param {
            GenericParam::Lifetime(param) => {
                if let Some(lifetime) = lifetime_args.next() {
                    substitute
                        .lifetimes
                        .insert(param.lifetime.ident.clone(), lifetime);
                }
            }
            GenericParam::Type(param) => {
                let value = match other_args.next() {
                    Some(GenericArgument::Type(ty)) => Some(ty.clone()),
                    Some(GenericArgument::Const(expr)) => {
                        Some(Type::Verbatim(quote::quote!(#expr)))
                    }
                    _ => param.default.clone(),
                };
                if let Some(value) = value {
                    substitute.types.insert(param.ident.clone(), value);
                }
            }
            GenericParam::Const(param) => {
                let value: Option<Expr> = match other_args.next() {
                    Some(GenericArgument::Type(ty)) => Some(parse_quote!(#ty)),
                    Some(GenericArgument::Const(expr)) => Some(expr.clone()),
                    _ => param.default.clone(),
                };
                if let Some(value) = value {
                    // A const argument in a type position, as `Codes<M>`, takes the braced form.
                    let braced = Type::Verbatim(quote::quote!({ #value }));
                    substitute.types.insert(param.ident.clone(), braced);
                    substitute.consts.insert(param.ident.clone(), value);
                }
            }
        }
    }

    if substitute.is_empty() {
        return;
    }

    substitute.visit_type_mut(body);
}

/// The values of an alias's own parameters, by name: a lifetime's by its name without the `'`, a
/// type's and a const's in a type position, and a const's in an expression.
#[derive(Default)]
struct Substitute {
    lifetimes: BTreeMap<Ident, Lifetime>,
    types: BTreeMap<Ident, Type>,
    consts: BTreeMap<Ident, Expr>,
}

impl Substitute {
    fn is_empty(&self) -> bool {
        self.lifetimes.is_empty() && self.types.is_empty() && self.consts.is_empty()
    }
}

impl VisitMut for Substitute {
    fn visit_type_mut(&mut self, ty: &mut Type) {
        if let Type::Path(TypePath { qself: None, path }) = ty
            && let Some(ident) = path.get_ident()
            && let Some(value) = self.types.get(ident)
        {
            *ty = value.clone();
            return;
        }
        visit_mut::visit_type_mut(self, ty);
    }

    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        if let Expr::Path(ExprPath {
            qself: None, path, ..
        }) = expr
            && let Some(ident) = path.get_ident()
            && let Some(value) = self.consts.get(ident)
        {
            *expr = value.clone();
            return;
        }
        visit_mut::visit_expr_mut(self, expr);
    }

    fn visit_lifetime_mut(&mut self, lifetime: &mut Lifetime) {
        if let Some(value) = self.lifetimes.get(&lifetime.ident) {
            *lifetime = value.clone();
        }
    }
}
