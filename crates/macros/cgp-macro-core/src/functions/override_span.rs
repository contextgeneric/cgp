use proc_macro2::{Group, Span, TokenStream, TokenTree};
use quote::ToTokens;
use syn::parse::Parse;
use syn::parse2;

/// Force every top-level token of `body` onto `span`, unconditionally, and
/// re-parse it into `T`.
///
/// This clobbers the span of *user-written* tokens too, so it is only for the
/// case where that is the intent: `check_components!` re-spans the context type
/// — a single user token, reused once per checked component — onto each
/// component in turn, so an unsatisfied-bound error is reported on the component
/// the user listed rather than on the one shared context token. To re-span a
/// *generated item* while leaving the user's tokens navigable, use
/// [`override_item_span`] instead.
pub fn override_span<T>(span: Span, body: &T) -> syn::Result<T>
where
    T: Parse + ToTokens,
{
    parse2(
        body.to_token_stream()
            .into_iter()
            .map(|mut tree| {
                tree.set_span(span);
                tree
            })
            .collect(),
    )
}

/// Re-span a generated item's *boundary* tokens onto `span` — its leading token
/// and its trailing token, nothing in between — and re-parse into `T`.
///
/// A macro builds an item from quasi-quoted tokens (`quote!`/`parse_internal!`),
/// which stamp every token they emit — the `impl` keyword, the trait reference,
/// the fully-qualified `exports` path, the `{ … }` body — with the macro's
/// `call_site` span, the whole invocation. A compiler error on the item's header
/// (a coherence conflict `E0119`, an unsatisfied bound) then underlines the
/// entire macro block instead of the entry the user wrote.
///
/// The compiler derives a generated item's span — and therefore that caret —
/// from its *first and last* tokens joined together (`first.to(last)`): with the
/// whole item at `call_site` the caret is the whole invocation, and re-spanning
/// just those two boundary tokens onto `span` collapses it onto the entry. The
/// interior tokens are deliberately left alone, and that is what keeps an editor
/// working: rust-analyzer maps a source token to an expanded one purely by source
/// range (hygiene is ignored), so a synthesized identifier — `IsProviderFor`,
/// `DelegateComponent` — re-spanned onto the entry would collide with the key the
/// user wrote, and go-to-definition on that key would then offer every collided
/// construct. Leaving the interior untouched keeps each synthesized reference at
/// `call_site` (never coinciding with a narrower user token) and each user token
/// — the wired provider, the target type, a per-entry generic — at its own span,
/// so navigation resolves to the one right definition.
///
/// The two boundary tokens re-spanned here are structural (a keyword and a
/// delimiter group), never references, so moving them onto the entry cannot
/// mislead the editor. Each is re-spanned only if it is itself synthesized, so a
/// hand-assembled item whose boundary token the user wrote is left untouched.
pub fn override_item_span<T>(span: Span, body: &T) -> syn::Result<T>
where
    T: Parse + ToTokens,
{
    let call_site_text = Span::call_site().source_text();
    let mut trees: Vec<TokenTree> = body.to_token_stream().into_iter().collect();

    if let Some(first) = trees.first_mut()
        && is_synthesized(first.span(), &call_site_text)
    {
        first.set_span(span);
    }
    if let Some(last) = trees.last_mut()
        && is_synthesized(last.span(), &call_site_text)
    {
        last.set_span(span);
    }

    parse2(trees.into_iter().collect())
}

/// Re-span every *synthesized* top-level token of `body` onto `span`, leaving the user's tokens at
/// their own spans, and re-parse into `T`.
///
/// This is for a fragment whose own span a diagnostic reads, such as a `where` bound or a type,
/// when the fragment mixes user tokens with synthesized ones: the synthesized ends otherwise widen
/// the fragment's span to the whole invocation. `span` must be a user token no resolvable name
/// shares (an operator such as `->`), since a synthesized reference moved onto it becomes, for an
/// editor, that token.
pub fn override_synthesized_span<T>(span: Span, body: &T) -> syn::Result<T>
where
    T: Parse + ToTokens,
{
    let call_site_text = Span::call_site().source_text();

    parse2(
        body.to_token_stream()
            .into_iter()
            .map(|mut tree| {
                if is_synthesized(tree.span(), &call_site_text) {
                    tree.set_span(span);
                }
                tree
            })
            .collect(),
    )
}

/// Re-span every *synthesized* token of `body` onto `span`, at every depth, leaving the user's
/// tokens at their own spans, and re-parse into `T`.
///
/// [`override_synthesized_span`] moves only the top-level tokens, so a synthesized call nested in a
/// group, such as one inside a `match` arm, keeps the macro's call site, and a `#[track_caller]`
/// location or an error caret on it points at the whole invocation. This variant recurses into
/// every group.
///
/// Precondition: `span` is a user token that no resolvable name shares, such as an operator, as for
/// [`override_synthesized_span`].
/// Postcondition: the result's tokens, read as text, equal `body`'s.
/// Postcondition: every token, and every group's delimiters, whose span is the macro's call site,
/// at any depth, has `span`; every other token keeps its own span. Without source text, as in
/// rust-analyzer, every token keeps its own span, as `is_synthesized` describes.
pub fn override_synthesized_span_deep<T>(span: Span, body: &T) -> syn::Result<T>
where
    T: Parse + ToTokens,
{
    let call_site_text = Span::call_site().source_text();

    parse2(respan_token_trees(body.to_token_stream(), &mut |tree| {
        is_synthesized(tree.span(), &call_site_text).then_some(span)
    }))
}

/// The empty place right before `tokens`. A generated path that begins here and ends at the
/// [place after](place_after) them has their span, so an error on the path marks `tokens`.
///
/// The result is `fallback` in the same cases as for [`place_after`].
pub fn place_before(tokens: &impl ToTokens, fallback: Span) -> Span {
    match tokens.to_token_stream().into_iter().next() {
        Some(first) if proc_macro::is_available() => first.span().unwrap().start().into(),
        _ => fallback,
    }
}

/// The empty place right after `tokens`. Generated tokens can stand there, since an editor finds no
/// word at an empty place.
///
/// The result is `fallback` when `tokens` is empty, and outside a procedural macro, as in the unit
/// tests of the macros.
pub fn place_after(tokens: &impl ToTokens, fallback: Span) -> Span {
    match tokens.to_token_stream().into_iter().last() {
        Some(last) if proc_macro::is_available() => last.span().unwrap().end().into(),
        _ => fallback,
    }
}

/// Rebuild `tokens` with each token tree, at every depth, given the span `choose` returns for it,
/// or its own span when `choose` returns `None`. A group's span is that of its delimiters; its
/// contents are chosen separately.
///
/// Postcondition: the result's tokens, read as text, equal `tokens`'.
/// Postcondition: `choose` is called once for every token tree at every depth, in source order,
/// with a group before its contents.
/// Postcondition: a group in which `choose` returns `None` for the group and for every tree inside
/// it is returned unchanged, keeping its open and close delimiters' own spans.
pub fn respan_token_trees(
    tokens: TokenStream,
    choose: &mut impl FnMut(&TokenTree) -> Option<Span>,
) -> TokenStream {
    respan_trees_tracking(tokens, choose).0
}

/// [`respan_token_trees`], also returning whether any tree at any depth was given a new span.
fn respan_trees_tracking(
    tokens: TokenStream,
    choose: &mut impl FnMut(&TokenTree) -> Option<Span>,
) -> (TokenStream, bool) {
    let mut changed = false;

    let trees = tokens
        .into_iter()
        .map(|tree| {
            let new_span = choose(&tree);

            let mut tree = match tree {
                TokenTree::Group(group) => {
                    let (inner, inner_changed) = respan_trees_tracking(group.stream(), choose);
                    if inner_changed {
                        changed = true;
                        // `Group::new` stamps the call site, so restore the group's own span unless
                        // `choose` replaces it below. A rebuilt group's delimiters share one span.
                        let mut rebuilt = Group::new(group.delimiter(), inner);
                        rebuilt.set_span(group.span());
                        TokenTree::Group(rebuilt)
                    } else {
                        TokenTree::Group(group)
                    }
                }
                other => other,
            };

            if let Some(span) = new_span {
                changed = true;
                tree.set_span(span);
            }

            tree
        })
        .collect();

    (trees, changed)
}

/// Whether `token_span` was stamped by `quote!`/`parse_internal!` rather than
/// carried in from user input. A synthesized token carries the macro's
/// `call_site` span, whose source text is the entire invocation; a user token's
/// source text is just that token, so the two never coincide.
///
/// Without source text, as in rust-analyzer's proc-macro server, no token counts
/// as synthesized. Every span there lacks source text, so a plain comparison
/// would match every token to `call_site` and move the user's tokens as well,
/// out of reach of the editor's hover and go-to-definition.
pub fn is_synthesized(token_span: Span, call_site_text: &Option<String>) -> bool {
    call_site_text.is_some() && token_span.source_text() == *call_site_text
}
