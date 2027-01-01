//! Where a user's doc comment lands on a table that `new` declares.
//!
//! The struct takes it, in place of the line that the macro writes for a table
//! without one. A nested table keeps the generated line.
//!
//! See cgp-knowledge-base/cgp/reference/macros/delegate_components.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_delegate_components;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

snapshot_delegate_components! {
    delegate_components! {
        /// The greetings of an application.
        ///
        /// Wire them as a group.
        new GreetingComponents {
            GreeterComponent: GreetHello,
        }
    }

    expand_documented_table(output) {
        insta::assert_snapshot!(output, @"
        /// The greetings of an application.
        ///
        /// Wire them as a group.
        pub struct GreetingComponents;
        impl DelegateComponent<GreeterComponent> for GreetingComponents {
            type Delegate = GreetHello;
        }
        impl<
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<GreeterComponent, __Context__, __Params__> for GreetingComponents
        where
            GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
        {}
        ")
    }
}
