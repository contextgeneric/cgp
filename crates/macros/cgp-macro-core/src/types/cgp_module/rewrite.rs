use std::collections::BTreeMap;

use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::visit_mut::{self, VisitMut};
use syn::{
    Expr, ExprPath, ExprStruct, GenericArgument, GenericParam, Ident, Item, Lifetime, PatStruct,
    PatTupleStruct, Path, PathArguments, QSelf, Token, Type, TypePath, parse_quote,
};

use crate::types::attributes::UseTypeAttributes;
use crate::types::cgp_module::{CONTEXT_MENTION, ModuleTypeKind, ModuleTypeNames};

/// The references to a module type that a rewrite reads.
#[derive(Clone, Copy)]
enum Reference {
    /// The type's bare name, as the author writes it: `Amount` or `Tagged<u8>`.
    Bare,
    /// A `pub` type's projection on `Self`, as the rewrite of the functions writes it:
    /// `Self::Amount` or `Self::Tagged<u8>`.
    Projection,
}

/// The form in which a rewrite names a module type. A type without parameters keeps its name in
/// every form, apart from a `pub` one in a projection.
enum NameForm<'a> {
    /// What the type stands for, as another type's body needs it: a struct or an enum as its
    /// inner item over its parameters, as `transfers_types::Amount<Currency, Quantity>`, and an
    /// alias as its own body, transitively.
    Inner {
        /// What the context is called there: an inner item's `__Context__`, or an alias's
        /// `Context`.
        context: &'a Ident,
        /// The aliases being inlined, outermost first, so a recursive alias, which Rust rejects
        /// with `E0391`, is left for rustc to report instead of looping.
        expanding: Vec<Ident>,
    },
    /// The alias over `Self`, as `Amount<Self>` or, with a module generic, `Amount<Self, T>`.
    Alias,
    /// The associated type of the module trait, as `Self::Amount`, for a `pub` type, and
    /// [`Alias`](Self::Alias) for a private one, which the trait does not have.
    Projection,
    /// The associated type through the module trait, here `Transfers` or `Transfers<T>`, as
    /// `<Self as Transfers>::Amount`.
    QualifiedProjection(&'a Type),
}

/// Rewrites each reference to a module type into the form that its place needs. There is one
/// constructor for each place, which says what is read there and what is written.
///
/// Every rewrite covers the reference's own arguments too, as in `Tagged<Amount>`. It leaves every
/// other type as written, a path of two or more segments such as `self::Amount` included.
pub struct RewriteModuleTypes<'a> {
    /// The module's types.
    names: &'a ModuleTypeNames,
    reads: Reference,
    writes: NameForm<'a>,
    /// Whether the visitor has rewritten a reference in a type position.
    pub rewritten: bool,
}

impl<'a> RewriteModuleTypes<'a> {
    fn new(names: &'a ModuleTypeNames, reads: Reference, writes: NameForm<'a>) -> Self {
        Self {
            names,
            reads,
            writes,
            rewritten: false,
        }
    }

    /// The rewrite of the body of an inner item, an alias, or a type without parameters. A struct
    /// or an enum with parameters becomes its inner item over them, as
    /// `transfers_types::Amount<Currency, Quantity>`, and an alias with parameters its own body,
    /// transitively. A bare `Self`, which stands for the context there, becomes `context`.
    pub fn in_type_body(names: &'a ModuleTypeNames, context: &'a Ident) -> Self {
        let writes = NameForm::Inner {
            context,
            expanding: Vec::new(),
        };
        Self::new(names, Reference::Bare, writes)
    }

    /// The rewrite of a function, and of a type or a bound in an attribute on the traits:
    ///
    /// - in a type position, a `pub` type becomes `Self::Amount`, a private type with parameters
    ///   its alias over `Self`, as `Mismatch<Self>` or `Mismatch<Self, T>`, and a private type
    ///   without parameters stays;
    /// - in an expression or a pattern, a struct or an enum with parameters becomes its inner item,
    ///   as `transfers_types::Amount { .. }`. The compiler infers its parameters where the author
    ///   writes no arguments, and arguments that the author writes stay as they are;
    /// - an item nested in the body stays as written, since it cannot name `Self` (`E0401`).
    ///
    /// Postcondition: outside nested items, no type position names a module type with parameters
    /// bare, and no expression or pattern path starts with one.
    pub fn in_functions(names: &'a ModuleTypeNames) -> Self {
        Self::new(names, Reference::Bare, NameForm::Projection)
    }

    /// The rewrite of a type or a bound that the author writes in an attribute of the module, for
    /// the impls: a module type with parameters becomes its alias over `Self`, never
    /// `Self::Amount`, which makes the impl depend on itself and overflows (`E0275`).
    ///
    /// Postcondition: no bare module type with parameters remains.
    pub fn in_impl_bounds(names: &'a ModuleTypeNames) -> Self {
        Self::new(names, Reference::Bare, NameForm::Alias)
    }

    /// The rewrite of the impls' predicates after the functions are lowered, and of the parameters
    /// of the impls' associated types, which come in the traits' form. An implicit argument's
    /// `HasField` bound comes from the argument's type after [`Self::in_functions`], so it names
    /// `Self::Amount`, which overflows (`E0275`) there and becomes `Amount<Self>`. A private type
    /// already reads `Mismatch<Self>` and stays.
    ///
    /// Postcondition: no projection `Self::T` of a `pub` module type remains.
    pub fn in_lowered_impl_bounds(names: &'a ModuleTypeNames) -> Self {
        Self::new(names, Reference::Projection, NameForm::Alias)
    }

    /// The rewrite of a builder step's signature, imports, parameters, and predicates, which
    /// [`Self::in_functions`] has rewritten before. The step's trait declares only its own
    /// `Output`, so `Self::Amount` would name a missing item there, and becomes
    /// `<Self as Transfers>::Amount` for the `module_trait` `Transfers`.
    ///
    /// Postcondition: no projection `Self::T` of a `pub` module type remains.
    pub fn in_step_signatures(names: &'a ModuleTypeNames, module_trait: &'a Type) -> Self {
        Self::new(
            names,
            Reference::Projection,
            NameForm::QualifiedProjection(module_trait),
        )
    }

    /// Rewrites the types that the imports name: the arguments of each import's trait, its context,
    /// an open type's own arguments, and the type of an equality.
    pub fn visit_imports_mut(&mut self, imports: &mut UseTypeAttributes) {
        for spec in &mut imports.attributes {
            for ty in spec.groundable_types_mut() {
                self.visit_type_mut(ty);
            }
            for type_ident in &mut spec.type_idents {
                if let Some(equals) = &mut type_ident.equals {
                    self.visit_type_mut(equals);
                }
            }
        }
    }

    /// The module type that `ty` refers to, with the reference's own arguments.
    fn read(&self, ty: &Type) -> Option<(Ident, Vec<GenericArgument>)> {
        match self.reads {
            Reference::Bare => module_type_path(ty, self.names),
            Reference::Projection => self_projection(ty, self.names),
        }
    }

    /// The module type `ident` in the form to write, with the reference's own arguments `args`,
    /// whose module types are rewritten already.
    fn write(&mut self, ident: &Ident, args: Vec<GenericArgument>) -> Type {
        let names = self.names;
        let name = &names.types[ident];

        match &self.writes {
            NameForm::Inner { context, expanding } => {
                if name.has_inner_item() {
                    let inner = names.inner_path(ident);
                    let params: Vec<GenericArgument> = name
                        .params
                        .iter()
                        .map(|param| param.argument(context))
                        .collect();
                    let lifetimes: Vec<GenericArgument> = name.lifetime_args().collect();
                    return type_with_args(&inner, insert_module_args(lifetimes, args, params));
                }

                match &name.kind {
                    ModuleTypeKind::Alias { generics, body }
                        if name.has_params() && !expanding.contains(ident) =>
                    {
                        let mut body = (**body).clone();
                        substitute_own_params(&mut body, generics, &args);
                        self.visit_alias_body(ident, &mut body);
                        body
                    }
                    _ => type_with_args(ident, args),
                }
            }
            NameForm::Projection if name.public => {
                let args = angle_bracketed(args);
                parse_quote!(Self::#ident #args)
            }
            NameForm::QualifiedProjection(module_trait) => {
                let args = angle_bracketed(args);
                parse_quote!(<Self as #module_trait>::#ident #args)
            }
            NameForm::Alias | NameForm::Projection => module_type_in_impls(names, ident, args),
        }
    }

    /// Rewrites the body of the alias `ident`, in which a reference to `ident` stays as written.
    fn visit_alias_body(&mut self, ident: &Ident, body: &mut Type) {
        if let NameForm::Inner { expanding, .. } = &mut self.writes {
            expanding.push(ident.clone());
        }
        self.visit_type_mut(body);
        if let NameForm::Inner { expanding, .. } = &mut self.writes {
            expanding.pop();
        }
    }

    /// Whether the visitor rewrites a function, whose expressions and patterns name the inner
    /// items and whose nested items stay.
    fn is_in_function(&self) -> bool {
        matches!(self.writes, NameForm::Projection)
    }

    /// Qualifies a path in an expression or a pattern of a function that starts with an inner item.
    fn qualify_value_path(&self, qself: &Option<QSelf>, path: &mut Path) {
        if self.is_in_function() && qself.is_none() {
            qualify_inner_item(path, self.names);
        }
    }
}

impl VisitMut for RewriteModuleTypes<'_> {
    // Signatures, method `where` clauses, `let` annotations, turbofish arguments, closure
    // annotations, and implicit arguments' types all reach `visit_type_mut`.
    fn visit_type_mut(&mut self, ty: &mut Type) {
        if let NameForm::Inner { context, .. } = &self.writes
            && let Type::Path(TypePath { qself: None, path }) = ty
            && path.is_ident(CONTEXT_MENTION)
        {
            *ty = parse_quote!(#context);
            return;
        }

        let Some((ident, mut args)) = self.read(ty) else {
            visit_mut::visit_type_mut(self, ty);
            return;
        };

        for arg in args.iter_mut() {
            self.visit_generic_argument_mut(arg);
        }

        *ty = self.write(&ident, args);
        self.rewritten = true;
    }

    fn visit_expr_struct_mut(&mut self, expr: &mut ExprStruct) {
        self.qualify_value_path(&expr.qself, &mut expr.path);
        visit_mut::visit_expr_struct_mut(self, expr);
    }

    // Also reached by a path pattern, such as `Outcome::Empty` in a `match` arm.
    fn visit_expr_path_mut(&mut self, expr: &mut ExprPath) {
        self.qualify_value_path(&expr.qself, &mut expr.path);
        visit_mut::visit_expr_path_mut(self, expr);
    }

    fn visit_pat_struct_mut(&mut self, pat: &mut PatStruct) {
        self.qualify_value_path(&pat.qself, &mut pat.path);
        visit_mut::visit_pat_struct_mut(self, pat);
    }

    fn visit_pat_tuple_struct_mut(&mut self, pat: &mut PatTupleStruct) {
        self.qualify_value_path(&pat.qself, &mut pat.path);
        visit_mut::visit_pat_tuple_struct_mut(self, pat);
    }

    fn visit_item_mut(&mut self, item: &mut Item) {
        // A nested item cannot name `Self` (`E0401`), so it cannot name a module type's
        // projection either; leave it as written.
        if !self.is_in_function() {
            visit_mut::visit_item_mut(self, item);
        }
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
    let name = &names.types[ident];
    let context: GenericArgument = parse_quote!(Self);
    let inserted = core::iter::once(context).chain(
        name.module_generics()
            .map(|(param, _)| parse_quote!(#param)),
    );
    let lifetimes: Vec<GenericArgument> = name.lifetime_args().collect();
    type_with_args(ident, insert_module_args(lifetimes, args, inserted))
}

/// A reference's arguments `args` with the module's `lifetimes` before its own lifetimes and
/// `inserted` after them, in the order an inner item and an alias declare their parameters.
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
    let args: Punctuated<GenericArgument, Token![,]> = args.into_iter().collect();
    PathArguments::AngleBracketed(parse_quote!(<#args>))
}

/// The type `path<args>`.
fn type_with_args(path: &impl ToTokens, args: Vec<GenericArgument>) -> Type {
    let args = angle_bracketed(args);
    parse_quote!(#path #args)
}

/// Puts the inner module before a path that starts with a struct or an enum with parameters, as
/// `transfers_types::Mismatch::Pair` for `Mismatch::Pair`.
///
/// The added name and its `::` take the place of the written name. The nightly compiler joins the
/// place of each `::`, so an error on the path would otherwise move to the macro.
fn qualify_inner_item(path: &mut Path, names: &ModuleTypeNames) {
    if path.leading_colon.is_some() {
        return;
    }
    let Some(first) = path.segments.first() else {
        return;
    };
    if names
        .get(&first.ident)
        .is_some_and(|name| name.has_inner_item())
    {
        let inner = names.inner_path(&first.ident);
        let colons = Token![::](first.ident.span());
        let written = core::mem::take(&mut path.segments).into_pairs();

        path.segments.push_value(inner.segments[0].clone());
        path.segments.push_punct(colons);
        path.segments.extend(written);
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
