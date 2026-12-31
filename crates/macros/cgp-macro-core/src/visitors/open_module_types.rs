use std::collections::BTreeMap;

use proc_macro2::Span;
use syn::punctuated::{Pair, Punctuated};
use syn::spanned::Spanned;
use syn::token::Brace;
use syn::visit_mut::{self, VisitMut};
use syn::{
    Expr, ExprPath, ExprStruct, FieldPat, FieldValue, Index, Member, Pat, PatPath, PatStruct,
    PatTupleStruct, Path, PathArguments, Token, parse_quote,
};

use crate::types::attributes::UseTypeAttribute;

/// Rewrites a consumer's expressions and patterns for its `open` imports, so a module type's
/// struct is reached through the module's alias with its arguments.
///
/// A bare alias cannot be inferred in an expression or a pattern (`E0284`), and a tuple struct can
/// be neither called nor matched through an alias (`E0423`, `E0532`), so each form becomes one
/// that compiles under the import's pin:
///
/// - **Struct:** `Amount { .. }`, in an expression or a pattern, becomes `Amount::<Self> { .. }`,
///   and `Tag { .. }` under `Tags<u8>.{open Tag}` becomes `Tag::<Self, u8> { .. }`.
/// - **Variant:** `Outcome::Held { .. }`, `Outcome::Done(x)`, and `Outcome::Empty` take the alias
///   on their first segment, as `Outcome::<Self>::Held { .. }`.
/// - **Tuple struct:** `Pair(a, b)`, in an expression or a pattern, becomes
///   `Pair::<Self> { 0: a, 1: b }`.
///
/// The alias's path is the trait's path with its last segment replaced by the type's own name, so
/// a renamed import, `ledger::Transfers.{open Amount as Money}`, turns `Money { .. }` into
/// `ledger::Amount::<Self> { .. }`.
///
/// The visitor cannot see whether a name is a tuple struct or an enum, since the module is another
/// item. It reads a call or a tuple pattern of a single-segment opened name as a tuple struct, and
/// a path of two or more segments as an enum's variant, which is the distinction the written code
/// already makes.
///
/// The visitor runs before [`SubstituteAbstractTypes`](crate::visitors::SubstituteAbstractTypes),
/// whose rewrite of a multi-segment expression path would otherwise name a variant through a
/// qualified path, which is unstable in a struct expression (`E0658`).
///
/// Postcondition: every struct expression, struct pattern, path expression or pattern of two or
/// more segments, tuple-struct call, and tuple-struct pattern whose first segment is an opened
/// alias, outside macro invocations, names the module's alias with its arguments, except a tuple
/// pattern with a `..` before another element, which stays as written. An error on the form stands
/// at the written name, or at the surplus argument or pattern of a tuple struct.
pub struct OpenModuleTypes {
    /// For each opened alias as written, the module's alias path with its turbofish arguments.
    pub opened: BTreeMap<String, Path>,
}

impl OpenModuleTypes {
    /// The visitor for the `open` imports among the grounded `specs`, or `None` when there is none.
    ///
    /// Precondition: `specs` are grounded, as `ground_specs` gives them, so a context that names
    /// another import is its projection in the emitted alias path; and their aliases are unique, as
    /// `forbid_duplicate_aliases` checks, since the map keeps one path per alias.
    pub fn new(specs: &[UseTypeAttribute]) -> Option<Self> {
        let opened: BTreeMap<String, Path> = specs
            .iter()
            .flat_map(|spec| {
                spec.type_idents
                    .iter()
                    .filter(|type_ident| type_ident.open)
                    .map(move |type_ident| {
                        (
                            type_ident.alias_ident().to_string(),
                            spec.open_alias_path(type_ident, true),
                        )
                    })
            })
            .collect();

        (!opened.is_empty()).then_some(Self { opened })
    }

    /// The alias path for `path`'s first segment, when that segment is an opened alias, written
    /// bare.
    fn opened_head(&self, path: &Path) -> Option<&Path> {
        let first = path.segments.first()?;

        if path.leading_colon.is_some() || !matches!(first.arguments, PathArguments::None) {
            return None;
        }

        self.opened.get(&first.ident.to_string())
    }

    /// Replaces `path`'s first segment with its opened alias path, when it is one.
    fn replace_head(&self, path: &mut Path) {
        if let Some(mut alias) = self.placed_alias(path) {
            let mut written = core::mem::take(&mut path.segments).into_pairs();

            // The `::` after the written name follows the alias, so it keeps its place.
            if let Some(Pair::Punctuated(_, colons)) = written.next() {
                alias.segments.push_punct(colons);
                alias.segments.extend(written);
            }
            *path = alias;
        }
    }

    /// The alias path of a tuple struct written as a single-segment opened name.
    fn opened_tuple_struct(&self, path: &Path) -> Option<Path> {
        (path.segments.len() == 1)
            .then(|| self.placed_alias(path))
            .flatten()
    }

    /// The alias path for `path`'s first segment, at the place of that segment.
    fn placed_alias(&self, path: &Path) -> Option<Path> {
        let mut alias = self.opened_head(path)?.clone();
        place_at(&mut alias, path.segments.first()?.ident.span());
        Some(alias)
    }
}

/// Gives `alias` the place `written` of the name that it replaces, apart from what stands between
/// `<` and `>`. rustc joins the places of a path's names, of each `::`, and of the `<` and the `>`.
/// An error on the path moves to the macro when one of them has the macro's place.
///
/// Postcondition: the path names the same item, since each name keeps the scope in which it
/// resolves.
fn place_at(alias: &mut Path, written: Span) {
    if let Some(colons) = &mut alias.leading_colon {
        *colons = Token![::](written);
    }
    for mut pair in alias.segments.pairs_mut() {
        if let Some(colons) = pair.punct_mut() {
            **colons = Token![::](written);
        }

        let segment = pair.value_mut();
        segment
            .ident
            .set_span(written.resolved_at(segment.ident.span()));
        if let PathArguments::AngleBracketed(args) = &mut segment.arguments {
            args.colon2_token = args.colon2_token.map(|_| Token![::](written));
            args.lt_token = Token![<](written);
            args.gt_token = Token![>](written);
        }
    }
}

/// The field `index` of a tuple struct, at the place of the argument or the pattern `written` for
/// it, so that an error on a surplus one stands there.
fn member_at(index: usize, written: &impl Spanned) -> Member {
    Member::Unnamed(Index {
        index: index as u32,
        span: written.span(),
    })
}

impl VisitMut for OpenModuleTypes {
    // `Amount { .. }` -> `Amount::<Self> { .. }`, and `Outcome::Held { .. }` likewise.
    fn visit_expr_struct_mut(&mut self, expr: &mut ExprStruct) {
        if expr.qself.is_none() {
            self.replace_head(&mut expr.path);
        }
        visit_mut::visit_expr_struct_mut(self, expr);
    }

    // `Outcome::Empty` and the callee of `Outcome::Done(x)` -> `Outcome::<Self>::…`. A single
    // segment names a value, such as a unit struct, which has no alias, so it stays.
    fn visit_expr_path_mut(&mut self, expr: &mut ExprPath) {
        if expr.qself.is_none() && expr.path.segments.len() > 1 {
            self.replace_head(&mut expr.path);
        }
        visit_mut::visit_expr_path_mut(self, expr);
    }

    // `Pair(a, b)` -> `Pair::<Self> { 0: a, 1: b }`.
    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        if let Expr::Call(call) = expr
            && let Expr::Path(callee) = call.func.as_ref()
            && callee.qself.is_none()
            && let Some(path) = self.opened_tuple_struct(&callee.path)
        {
            let fields: Punctuated<FieldValue, Token![,]> = call
                .args
                .iter()
                .enumerate()
                .map(|(index, arg)| FieldValue {
                    attrs: Vec::new(),
                    member: member_at(index, arg),
                    colon_token: Some(Default::default()),
                    expr: arg.clone(),
                })
                .collect();

            let mut braces: ExprStruct = parse_quote!(#path { #fields });
            braces.attrs = core::mem::take(&mut call.attrs);
            braces.brace_token = Brace {
                span: call.paren_token.span,
            };
            *expr = Expr::Struct(braces);
        }
        visit_mut::visit_expr_mut(self, expr);
    }

    fn visit_pat_mut(&mut self, pat: &mut Pat) {
        // `Pair(a, b)` -> `Pair::<Self> { 0: a, 1: b }`.
        let braces = match pat {
            Pat::TupleStruct(tuple) if tuple.qself.is_none() => self
                .opened_tuple_struct(&tuple.path)
                .and_then(|path| tuple_to_struct_pattern(tuple, path)),
            _ => None,
        };

        if let Some(braces) = braces {
            *pat = Pat::Struct(braces);
        }

        match pat {
            Pat::Struct(PatStruct {
                qself: None, path, ..
            }) => self.replace_head(path),
            // `Outcome::Done(x)` keeps its form with its head replaced, and `Outcome::Empty` too.
            // A single-segment tuple pattern left here holds a `..` before another element, which
            // stays as written, and a single-segment path is a binding.
            Pat::TupleStruct(PatTupleStruct {
                qself: None, path, ..
            })
            | Pat::Path(PatPath {
                qself: None, path, ..
            }) if path.segments.len() > 1 => self.replace_head(path),
            _ => {}
        }

        visit_mut::visit_pat_mut(self, pat);
    }
}

/// The braces form of a tuple-struct pattern, `Pair::<Self> { 0: a, 1: b }`, with a trailing `..`
/// kept as the struct pattern's rest.
///
/// A `..` before another element leaves the later elements' field indices unknown, since the
/// struct's arity is in another item, so such a pattern gives `None` and stays as written, where
/// rustc reports it (`E0532`).
fn tuple_to_struct_pattern(tuple: &PatTupleStruct, path: Path) -> Option<PatStruct> {
    let mut elems: Vec<&Pat> = tuple.elems.iter().collect();

    let rest = match elems.last() {
        Some(Pat::Rest(pat_rest)) => {
            let pat_rest = pat_rest.clone();
            elems.pop();
            Some(pat_rest)
        }
        _ => None,
    };

    if elems.iter().any(|elem| matches!(elem, Pat::Rest(_))) {
        return None;
    }

    let fields: Punctuated<FieldPat, Token![,]> = elems
        .into_iter()
        .enumerate()
        .map(|(index, elem)| FieldPat {
            attrs: Vec::new(),
            member: member_at(index, elem),
            colon_token: Some(Default::default()),
            pat: Box::new(elem.clone()),
        })
        .collect();

    Some(PatStruct {
        attrs: tuple.attrs.clone(),
        qself: None,
        path,
        brace_token: Brace {
            span: tuple.paren_token.span,
        },
        fields,
        rest,
    })
}
