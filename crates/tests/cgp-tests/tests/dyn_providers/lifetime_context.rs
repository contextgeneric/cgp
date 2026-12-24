//! A context with a lifetime parameter stores a dyn value whose trait names the context, and a
//! provider chosen through it reads the context's borrowed field.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use core::marker::PhantomData;

use cgp::core::component::{AsDyn, UseDyn};
use cgp::core::field::traits::HasField;
use cgp::prelude::*;

#[cgp_component(Prefixer)]
#[derive_dyn]
pub trait CanPrefix {
    fn prefix(&self, name: &str) -> String;
}

// `#[implicit] title: &str` would require a `'static` field value, so the provider bounds the field
// without `'static`, which a field of `&'a str` meets.
#[cgp_impl(new PrefixWithTitle)]
#[uses(HasField<Symbol!("title"), Value: AsRef<str>>)]
impl Prefixer {
    fn prefix(&self, name: &str) -> String {
        let title = self.get_field(PhantomData::<Symbol!("title")>).as_ref();
        format!("{title} {name}")
    }
}

#[derive(HasField)]
pub struct App<'a> {
    pub title: &'a str,
    pub prefixer: Box<dyn DynPrefixer<App<'a>>>,
}

delegate_components! {
    <'a> App<'a> {
        PrefixerComponent: UseDyn<Symbol!("prefixer")>,
    }
}

// Concern: the field's dyn type names `App<'a>`, so the dyn value or the `UseDyn` impl could tie
//   `'a` to `'static`, and a context that borrows for less could not be built.
// Handled: the dyn type's default `'static` bound applies to the value, which `AsDyn<P>` meets
//   since it holds no borrow, and the `UseDyn` impl's bounds hold for every `'a`.
// Property: for all lifetimes 'a, a context `App<'a>` wired to `UseDyn` over a field holding
//   `AsDyn<P>` returns `P`'s answer, which reads the context's borrowed field.
// Relies on: `AsDyn<P>`'s forwarding, which `configuration_selects_the_provider.rs` tests.
// Inputs: a title that lives only inside the test, so `'a` is shorter than `'static`.
#[test]
fn a_context_that_borrows_reaches_its_dyn_value() {
    let title = String::from("Dr.");
    let app = App {
        title: &title,
        prefixer: Box::new(AsDyn::<PrefixWithTitle>::new()),
    };

    assert_eq!(app.prefix("Ada"), "Dr. Ada");
}
