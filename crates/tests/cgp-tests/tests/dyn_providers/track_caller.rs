//! A `#[track_caller]` method keeps reporting its caller's location through the dyn-compatible
//! trait, as it does when the provider is wired statically.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use cgp::core::component::{AsDyn, UseDyn};
use cgp::prelude::*;

#[cgp_component(CallSiteReporter)]
#[derive_dyn]
pub trait CanReportCallSite {
    #[track_caller]
    fn call_site(&self) -> u32;
}

#[cgp_impl(new ReportLine)]
impl CallSiteReporter {
    fn call_site(&self) -> u32 {
        core::panic::Location::caller().line()
    }
}

#[derive(HasField)]
pub struct App {
    pub reporter: Box<dyn DynCallSiteReporter<App>>,
}

delegate_components! {
    App {
        CallSiteReporterComponent: UseDyn<Symbol!("reporter")>,
    }
}

// Concern: the call passes through the `UseDyn` impl and the dyn-compatible trait before it
//   reaches the provider, so the provider could report a line inside the generated code.
// Handled: the dyn-compatible trait's declaration of `call_site` keeps `#[track_caller]`, which
//   then applies to every impl of it, as the provider trait's declaration does.
// Property: for all calls `c.call_site()` through `UseDyn`, the reported line is the caller's.
#[test]
fn the_reported_line_is_the_callers() {
    let app = App {
        reporter: Box::new(AsDyn::<ReportLine>::new()),
    };

    let expected = line!() + 1;
    let reported = app.call_site();

    assert_eq!(reported, expected);
}
