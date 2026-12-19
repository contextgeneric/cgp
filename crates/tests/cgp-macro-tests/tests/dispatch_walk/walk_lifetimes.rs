//! `classify_walk_lifetime` over the small domain of a marked input's position, form, lifetime
//! kind, asynchrony, and the places that name its lifetime. The expected case comes from a model
//! of the walk's lifetime rules in
//! cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dispatch.md, *Behavior and corner
//! cases*, over the case's parameters rather than its signature.

use cgp_macro_core::types::dispatch::{
    DispatchForm, DispatchPosition, WalkLifetime, classify_walk_lifetime,
};
use syn::{Lifetime, Signature};

/// Where the marked input stands, and how the signature writes it.
#[derive(Clone, Copy, Debug)]
enum Place {
    /// The receiver, as the provider trait writes it: a `__context__` argument.
    ProviderReceiver,
    /// The receiver, as a plain trait writes it: `self`.
    SelfReceiver,
    /// An argument after the context.
    Argument,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Form {
    Owned,
    Ref,
    Mut,
}

/// The lifetime the marked borrow names.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Elided,
    /// The method's own `'b`.
    Method,
    /// A lifetime the method does not declare, as a trait's `'t`.
    Trait,
    Static,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Asyncness {
    Sync,
    AsyncFn,
    ImplFuture,
}

/// Where else the signature names the borrow's lifetime, or a reference that elision may tie to
/// it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Elsewhere {
    Nowhere,
    /// The output is a reference, with the borrow's lifetime when it has a name.
    Output,
    /// Another input is a reference, with the borrow's lifetime when it has a name.
    OtherInput,
    /// Both another input and the output are such references.
    Both,
    /// A type parameter of the method is bounded by the borrow's lifetime when it has a name.
    Bound,
}

#[derive(Clone, Copy, Debug)]
struct Case {
    place: Place,
    form: Form,
    kind: Kind,
    asyncness: Asyncness,
    elsewhere: Elsewhere,
}

impl Case {
    fn lifetime_text(&self) -> &'static str {
        match self.kind {
            Kind::Elided => "",
            Kind::Method => "'b ",
            Kind::Trait => "'t ",
            Kind::Static => "'static ",
        }
    }

    fn signature(&self) -> Signature {
        let lifetime = self.lifetime_text();
        let borrow = match self.form {
            Form::Owned => String::new(),
            Form::Ref => format!("&{lifetime}"),
            Form::Mut => format!("&{lifetime}mut "),
        };

        let marked = match self.place {
            Place::ProviderReceiver => format!("__context__: {borrow}__Context__"),
            Place::SelfReceiver => format!("{borrow}self"),
            Place::Argument => format!("__context__: &__Context__, value: {borrow}T"),
        };

        let reference = format!("&{lifetime}str");
        let other = match self.elsewhere {
            Elsewhere::OtherInput | Elsewhere::Both => format!(", other: {reference}"),
            _ => String::new(),
        };
        let value = match self.elsewhere {
            Elsewhere::Output | Elsewhere::Both => reference,
            _ => "u8".to_owned(),
        };

        let (asyncness, output) = match self.asyncness {
            Asyncness::Sync => ("", value),
            Asyncness::AsyncFn => ("async ", value),
            Asyncness::ImplFuture => ("", format!("impl ::core::future::Future<Output = {value}>")),
        };
        let generics = match (self.kind, self.elsewhere) {
            (Kind::Method, Elsewhere::Bound) => "<'b, U: 'b>",
            (Kind::Method, _) => "<'b>",
            (Kind::Trait, Elsewhere::Bound) => "<U: 't>",
            (Kind::Static, Elsewhere::Bound) => "<U: 'static>",
            (Kind::Elided, Elsewhere::Bound) => "<U>",
            _ => "",
        };

        let text = format!("{asyncness}fn m{generics}({marked}{other}) -> {output}");
        syn::parse_str(&text).unwrap_or_else(|error| panic!("parsing `{text}` failed: {error}"))
    }

    fn dispatch_form(&self) -> DispatchForm {
        let lifetime: Option<Lifetime> = match self.kind {
            Kind::Elided => None,
            Kind::Method => Some(syn::parse_quote!('b)),
            Kind::Trait => Some(syn::parse_quote!('t)),
            Kind::Static => Some(syn::parse_quote!('static)),
        };

        match self.form {
            Form::Owned => DispatchForm::Owned,
            Form::Ref => DispatchForm::Ref(lifetime),
            Form::Mut => DispatchForm::Mut(lifetime),
        }
    }

    fn position(&self) -> DispatchPosition {
        match self.place {
            Place::ProviderReceiver | Place::SelfReceiver => DispatchPosition::Receiver,
            Place::Argument => DispatchPosition::Argument(0),
        }
    }

    fn marked_index(&self) -> usize {
        match self.place {
            Place::ProviderReceiver | Place::SelfReceiver => 0,
            Place::Argument => 1,
        }
    }

    /// The case the walk's lifetime rules give: an owned form borrows nothing; a borrow of a
    /// lifetime the method does not declare is fixed at it; any other borrow is quantified, and
    /// lifetime-free when the method is asynchronous and nothing but the marked input names the
    /// walk's lifetime. The walk names a method lifetime wherever the signature writes it, and,
    /// under receiver dispatch only, the output's elided references, which elision ties to the
    /// receiver.
    fn expected(&self) -> WalkLifetime {
        if self.form == Form::Owned {
            return WalkLifetime::Owned;
        }

        match self.kind {
            Kind::Trait => return WalkLifetime::Fixed(syn::parse_quote!('t)),
            Kind::Static => return WalkLifetime::Fixed(syn::parse_quote!('static)),
            Kind::Elided | Kind::Method => {}
        }

        let receiver = !matches!(self.place, Place::Argument);
        let named_elsewhere = match (self.kind, self.elsewhere) {
            (_, Elsewhere::Nowhere) => false,
            (Kind::Method, _) => true,
            (_, Elsewhere::Output | Elsewhere::Both) => receiver,
            (_, Elsewhere::OtherInput | Elsewhere::Bound) => false,
        };

        if self.asyncness != Asyncness::Sync && !named_elsewhere {
            WalkLifetime::QuantifiedLifetimeFree
        } else {
            WalkLifetime::Quantified
        }
    }
}

fn cases() -> Vec<Case> {
    let mut cases = Vec::new();

    for place in [
        Place::ProviderReceiver,
        Place::SelfReceiver,
        Place::Argument,
    ] {
        for asyncness in [Asyncness::Sync, Asyncness::AsyncFn, Asyncness::ImplFuture] {
            for elsewhere in [
                Elsewhere::Nowhere,
                Elsewhere::Output,
                Elsewhere::OtherInput,
                Elsewhere::Both,
                Elsewhere::Bound,
            ] {
                cases.push(Case {
                    place,
                    form: Form::Owned,
                    kind: Kind::Elided,
                    asyncness,
                    elsewhere,
                });

                for form in [Form::Ref, Form::Mut] {
                    for kind in [Kind::Elided, Kind::Method, Kind::Trait, Kind::Static] {
                        cases.push(Case {
                            place,
                            form,
                            kind,
                            asyncness,
                            elsewhere,
                        });
                    }
                }
            }
        }
    }

    cases
}

// Property: the postcondition of classify_walk_lifetime, which the walk's lifetime rules give
//   for each marked input.
// Inputs: every combination of the marked input's place, form, lifetime kind, asynchrony, and
//   the other places that name its lifetime, each named in the failure message.
#[test]
fn each_marked_input_takes_the_case_its_lifetime_rules_give() {
    for case in cases() {
        let signature = case.signature();
        let actual = classify_walk_lifetime(
            &signature,
            &case.dispatch_form(),
            &case.position(),
            case.marked_index(),
        );

        assert_eq!(
            actual,
            case.expected(),
            "the walk lifetime of {case:?}, for `{}`",
            quote::ToTokens::to_token_stream(&signature)
        );
    }
}
