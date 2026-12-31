use itertools::Itertools;
use proc_macro2::{Group, Ident, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::visit_mut::{self, VisitMut};
use syn::{ExprPath, Item, Macro, Path, QSelf, Token, Type, TypePath};

use crate::functions::ungrouped;

/// Rewrites the `Self` type (and `Self::Foo` paths) to the context type,
/// skipping any `Self::Item` whose associated type or const is declared locally
/// in the block, so the block's own associated items are left intact.
///
/// Postcondition: a `Self::f` becomes the `f` of the context, whatever kind of
/// type the context is: `App::f` for a plain path, and `<(u8, u8)>::f` for any
/// other type, which Rust takes before a `::` only in angle brackets. A plain
/// path stays without them, since it alone can name an enum, and Rust rejects
/// `<Shape>::V { x: 1 }`.
pub struct ReplaceSelfTypeVisitor<'a> {
    /// The type `Self` becomes.
    pub replaced_type: &'a Type,
    /// The associated items to leave alone.
    pub skip_assoc_items: &'a Vec<Ident>,
}

impl ReplaceSelfTypeVisitor<'_> {
    /// Whether `path` starts with the `Self` that stands for the context.
    fn starts_with_context(&self, path: &Path) -> bool {
        path.segments
            .first()
            .is_some_and(|first| first.ident == "Self")
            && !path
                .segments
                .get(1)
                .is_some_and(|second| self.skip_assoc_items.contains(&second.ident))
    }

    fn replace_self_in_path(&self, path: &mut Path) {
        if self.starts_with_context(path)
            && let Some(context) = plain_path(self.replaced_type)
        {
            let rest: Vec<_> = path.segments.iter().skip(1).cloned().collect();
            let mut new_path = context.clone();
            new_path.segments.extend(rest);
            *path = new_path;
        }
    }

    /// Rewrites `Self::f` to `<Context>::f` for a context that is no plain path.
    fn qualify_self_path(&self, qself: &mut Option<QSelf>, path: &mut Path) {
        if qself.is_some()
            || path.segments.len() < 2
            || !self.starts_with_context(path)
            || plain_path(self.replaced_type).is_some()
        {
            return;
        }

        let place = path.segments[0].ident.span();

        *qself = Some(QSelf {
            lt_token: Token![<](place),
            ty: Box::new(ungrouped(self.replaced_type).clone()),
            position: 0,
            as_token: None,
            gt_token: Token![>](place),
        });
        path.leading_colon = Some(Token![::](place));
        path.segments = path.segments.iter().skip(1).cloned().collect();
    }
}

impl VisitMut for ReplaceSelfTypeVisitor<'_> {
    fn visit_type_mut(&mut self, ty: &mut Type) {
        // Handle standalone `Self` type — replaced_type may not be a path (e.g. a reference),
        // so we must replace the whole Type node here rather than going through visit_path_mut.
        if let Type::Path(type_path) = ty
            && type_path.qself.is_none()
            && type_path.path.segments.len() == 1
            && type_path.path.segments[0].ident == "Self"
        {
            *ty = self.replaced_type.clone();
            return;
        }
        visit_mut::visit_type_mut(self, ty);
    }

    fn visit_type_path_mut(&mut self, type_path: &mut TypePath) {
        visit_mut::visit_type_path_mut(self, type_path);
        self.qualify_self_path(&mut type_path.qself, &mut type_path.path);
    }

    fn visit_expr_path_mut(&mut self, expr_path: &mut ExprPath) {
        visit_mut::visit_expr_path_mut(self, expr_path);
        self.qualify_self_path(&mut expr_path.qself, &mut expr_path.path);
    }

    fn visit_path_mut(&mut self, path: &mut Path) {
        // Handles Self::Foo in type paths (multi-segment) and Self in expression/struct paths.
        // Single-segment Self in type position is already handled by visit_type_mut above.
        self.replace_self_in_path(path);
        visit_mut::visit_path_mut(self, path);
    }

    fn visit_macro_mut(&mut self, mac: &mut Macro) {
        mac.tokens = replace_self_type_in_token_stream(
            core::mem::take(&mut mac.tokens),
            &ContextTokens::new(self.replaced_type),
            self.skip_assoc_items,
        );
    }

    fn visit_item_mut(&mut self, _item: &mut Item) {
        // A block-nested item (`impl`, `trait`, `fn`, …) does not inherit the
        // enclosing impl's `Self`, so its `Self` references name that item's own
        // type. Stop before descending into it.
    }
}

/// The path that names `context`, when it is one that can stand before a `::`.
fn plain_path(context: &Type) -> Option<&Path> {
    match ungrouped(context) {
        Type::Path(TypePath { qself: None, path }) => Some(path),
        _ => None,
    }
}

/// The tokens that stand for `Self` in the body of a macro, where nothing tells an expression from
/// a pattern or a type.
struct ContextTokens {
    /// In place of a `Self` alone.
    alone: TokenStream,
    /// In place of the `Self` in `Self::f`.
    before_path: TokenStream,
}

impl ContextTokens {
    fn new(context: &Type) -> Self {
        match plain_path(context) {
            // An expression path has a turbofish, as `Vec::<T>`, which Rust takes in expressions,
            // patterns, and types alike.
            Some(path) => {
                let tokens = ExprPath {
                    attrs: Vec::new(),
                    qself: None,
                    path: path.clone(),
                }
                .to_token_stream();

                Self {
                    alone: tokens.clone(),
                    before_path: tokens,
                }
            }
            None => {
                let ungrouped = ungrouped(context);

                Self {
                    alone: context.to_token_stream(),
                    before_path: quote!(<#ungrouped>),
                }
            }
        }
    }
}

/// Replaces `Self` in a macro body's tokens. Each group keeps its place, so an error on an
/// expression that ends in one, such as a call, stays on the expression.
fn replace_self_type_in_token_stream(
    stream: TokenStream,
    context: &ContextTokens,
    local_assoc_items: &Vec<Ident>,
) -> TokenStream {
    let mut result_stream: Vec<TokenTree> = Vec::new();

    let mut token_iter = stream.into_iter().multipeek();

    while let Some(tree) = token_iter.next() {
        match tree {
            TokenTree::Ident(ident) if ident == "Self" => {
                let is_path = matches!(token_iter.peek(), Some(TokenTree::Punct(p)) if p.as_char() == ':')
                    && matches!(token_iter.peek(), Some(TokenTree::Punct(p)) if p.as_char() == ':');

                // `Self` stays in a `Self::Item` that names a local associated type or const.
                let names_local_item = is_path
                    && matches!(token_iter.peek(), Some(TokenTree::Ident(name)) if local_assoc_items.contains(name));

                if names_local_item {
                    result_stream.push(TokenTree::Ident(ident));
                } else if is_path {
                    result_stream.extend(context.before_path.clone());
                } else {
                    result_stream.extend(context.alone.clone());
                }
            }
            TokenTree::Group(group) => {
                let replaced_stream =
                    replace_self_type_in_token_stream(group.stream(), context, local_assoc_items);
                let mut replaced_group = Group::new(group.delimiter(), replaced_stream);
                replaced_group.set_span(group.span());

                result_stream.push(TokenTree::Group(replaced_group));
            }
            tree => result_stream.push(tree),
        }
    }

    result_stream.into_iter().collect()
}
