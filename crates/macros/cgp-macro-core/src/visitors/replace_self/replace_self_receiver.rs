use proc_macro2::{Ident, Span};
use quote::ToTokens;
use syn::spanned::Spanned;
use syn::visit_mut::VisitMut;
use syn::{FnArg, Item, Receiver, Signature, Token, Type, parse_quote};

use crate::functions::{is_synthesized, respan_token_trees};
use crate::visitors::ident_in_place;

/// Rewrites a method's `self` receiver into an explicit context parameter,
/// preserving the reference and mutability shape (`&self` → `ctx: &Context`,
/// `&mut self` → `ctx: &mut Context`, `self` → `ctx: Context`).
pub struct ReplaceSelfReceiverVisitor<'a> {
    /// The identifier the receiver becomes.
    pub replaced_ident: &'a Ident,
    /// The type the receiver becomes.
    pub replaced_type: &'a Type,
}

impl<'a> VisitMut for ReplaceSelfReceiverVisitor<'a> {
    fn visit_signature_mut(&mut self, sig: &mut Signature) {
        if let Some(arg) = sig.inputs.first_mut()
            && let FnArg::Receiver(receiver) = arg
        {
            *arg = replace_self_receiver(receiver, self.replaced_ident, self.replaced_type);
        }
    }

    fn visit_item_mut(&mut self, _item: &mut Item) {
        // A block-nested item (`impl`, `trait`, `fn`, …) introduces its own
        // `self`, so its receivers belong to that item, not the enclosing
        // context. Stop before descending into it.
    }
}

/// Rewrites one receiver into an explicit context parameter.
///
/// The parameter stands at the receiver, so that an error on it, and an editor's jump to it from a
/// `self` in the body, lead there: its name at the `self`, and a type that the macro wrote, behind
/// a reference, at the `&`. A label or a proposed edit such as `&mut self` then fits what the
/// program wrote.
///
/// A type that the program wrote, such as the concrete context of a provider, keeps its own place.
/// Otherwise, each method with a `&self` would repeat an error or a warning on that type at the
/// `&`.
pub fn replace_self_receiver(
    receiver: &mut Receiver,
    replaced_ident: &Ident,
    replaced_type: &Type,
) -> FnArg {
    let ident = ident_in_place(replaced_ident, receiver.self_token.span);
    let mutability = &receiver.mutability;

    match &receiver.reference {
        Some((and, lifetime)) => {
            let place = and.span();
            let call_site_text = Span::call_site().source_text();
            let context_type = respan_token_trees(replaced_type.to_token_stream(), &mut |tree| {
                is_synthesized(tree.span(), &call_site_text).then(|| place.resolved_at(tree.span()))
            });
            // The `&` resolves as the macro's own. With the program's resolution, the compiler
            // would join its place with that of a type that the program wrote elsewhere.
            let and = Token![&](place.resolved_at(replaced_ident.span()));
            parse_quote!(#ident : #and #lifetime #mutability #context_type)
        }
        // The `mut` of an owned receiver, `mut self`, binds the parameter and not the type, so it
        // precedes the identifier.
        None => parse_quote!(#mutability #ident : #replaced_type),
    }
}
