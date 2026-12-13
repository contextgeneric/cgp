//! A lifetime and a const `#[generics]` parameter reach the module types that use them: a field
//! that borrows for `'a` and an array of `N` compile, where the macro once left `'a` undeclared
//! and declared `N` as a type.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_module]
#[generics('a)]
pub mod views {
    use core::marker::PhantomData;

    /// A name borrowed for the module's lifetime.
    pub struct View {
        pub name: &'a str,
        pub context: PhantomData<Self>,
    }

    /// A view of `name`.
    pub fn view(name: &'a str) -> View {
        View {
            name,
            context: PhantomData,
        }
    }
}

#[cgp_module]
#[generics(const N: usize)]
pub mod code_lists {
    use core::marker::PhantomData;

    /// `N` codes.
    pub struct CodeList {
        pub bytes: [u8; N],
        pub context: PhantomData<Self>,
    }

    /// `N` zero codes.
    pub fn zeros() -> CodeList {
        CodeList {
            bytes: [0; N],
            context: PhantomData,
        }
    }
}

pub struct App;

// Concern: a module type that borrows for a `#[generics]` lifetime left it undeclared on the
//   hidden item (`E0261`), so the macro rejected lifetimes until the hidden items declared them.
// Handled: every module type takes the module's lifetimes first, on its hidden item and its alias.
// Property: for all `name: &'a str`, `<App as Views<'a>>::view(name).name == name`, and the alias
//   `View<'a, App>` names the associated type.
// Reaches: `view` builds the hidden item through the struct expression the macro renames, and the
//   `let` names the alias with the module's lifetime first.
#[test]
fn a_module_lifetime_reaches_the_type_that_borrows_for_it() {
    let name = String::from("ledger");
    let view: View<'_, App> = <App as Views<'_>>::view(&name);
    assert_eq!(view.name, "ledger");
}

// Concern: a module type that holds `[u8; N]` for a `#[generics]` const got `N` declared as a type
//   parameter of its hidden item, so the array length found no value `N` (`E0425`), and the macro
//   rejected consts until the hidden items declared them as consts.
// Handled: the hidden item and the alias declare `N` as `const N: usize`.
// Property: for all `N`, `<App as CodeLists<N>>::zeros().bytes == [0; N]`.
// Reaches: `zeros` builds the array of `N` in the hidden item, under two values of `N`.
#[test]
fn a_module_const_reaches_the_type_that_holds_an_array_of_it() {
    let four: CodeList<App, 4> = <App as CodeLists<4>>::zeros();
    assert_eq!(four.bytes, [0; 4]);

    let none: CodeList<App, 0> = <App as CodeLists<0>>::zeros();
    assert_eq!(none.bytes, [0; 0]);
}
