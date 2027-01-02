//! A component with several methods, whose marked arguments stand at different positions.

use cgp::core::component::UseDynDispatch;
use cgp::prelude::*;

#[cgp_component(Joiner)]
#[derive_dyn_dispatch]
pub trait CanJoin<Value> {
    fn wrap(&self, #[dispatch] value: &Value, left: &str, right: &str) -> String;

    fn swap(&self, #[dispatch] value: &Value, left: &str, right: &str) -> String;

    fn list(&self, left: &str, #[dispatch] value: &Value, right: &str) -> String;
}

#[cgp_impl(new JoinText)]
impl Joiner<String> {
    fn wrap(&self, value: &String, left: &str, right: &str) -> String {
        format!("{left}({value}){right}")
    }

    fn swap(&self, value: &String, left: &str, right: &str) -> String {
        format!("{right}({value}){left}")
    }

    fn list(&self, left: &str, value: &String, right: &str) -> String {
        format!("{left},{value},{right}")
    }
}

pub type AnyValue = Box<dyn DynDispatchJoiner<App>>;

pub struct App;

delegate_components! {
    App {
        open JoinerComponent;

        @JoinerComponent.String: JoinText,
        @JoinerComponent.AnyValue: UseDynDispatch,
    }
}

// Concern: `wrap` and `swap` have one signature, and two arguments have one type, so a call of the
//   wrong method, or with its arguments exchanged, would compile.
// Handled: each impl names the method, and takes the arguments in the order of the signature.
// Property: for all methods `m` of a component and all other arguments `a`, `c.m(&p, a)` returns
//   what `c.m(&v, a)` does, where `p` holds `v` as a trait object.
// Inputs: two values of `left` and `right` that no exchange leaves equal.
#[test]
fn each_method_gets_its_own_arguments() {
    let value: AnyValue = Box::new("v".to_owned());

    assert_eq!(App.wrap(&value, "l", "r"), "l(v)r");
    assert_eq!(App.swap(&value, "l", "r"), "r(v)l");
    assert_eq!(App.list("l", &value, "r"), "l,v,r");
}
