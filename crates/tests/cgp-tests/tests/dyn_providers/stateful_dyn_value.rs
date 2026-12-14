//! A value with state that implements the dyn-compatible trait directly, in the user's crate,
//! serves as the dyn value as an `AsDyn` provider does.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use std::cell::RefCell;
use std::rc::Rc;

use cgp::core::component::UseDyn;
use cgp::prelude::*;

#[cgp_component(Notifier)]
#[derive_dyn]
pub trait CanNotify {
    fn notify(&self, recipient: &str, message: &str);
}

/// Records each notification instead of sending it, as a test's stand-in would.
#[derive(Default)]
pub struct RecordingNotifier {
    pub sent: RefCell<Vec<(String, String)>>,
}

impl<Context> DynNotifier<Context> for RecordingNotifier {
    fn notify(&self, _context: &Context, recipient: &str, message: &str) {
        self.sent
            .borrow_mut()
            .push((recipient.to_owned(), message.to_owned()));
    }
}

#[derive(HasField)]
pub struct App {
    pub notifier: Box<dyn DynNotifier<App>>,
}

delegate_components! {
    App {
        NotifierComponent: UseDyn<Symbol!("notifier")>,
    }
}

/// A recorder shared between the test and the context's `Box`.
pub struct SharedRecorder(pub Rc<RecordingNotifier>);

impl<Context> DynNotifier<Context> for SharedRecorder {
    fn notify(&self, context: &Context, recipient: &str, message: &str) {
        self.0.notify(context, recipient, message);
    }
}

// Property: for all contexts c wired `UseDyn<Tag>` over a field holding a value v of a type that
//   implements the dyn-compatible trait, `c.notify(r, m)` calls v's `notify` with c, r, and m.
// Relies on: `Box`'s `Deref`.
// Inputs: a recorder with state, which no zero-sized provider can be, in a `Box<dyn …>` field
//   without auto traits, and two calls, whose order the recorder keeps.
#[test]
fn a_stateful_value_receives_every_call() {
    let recorder = Rc::new(RecordingNotifier::default());
    let app = App {
        notifier: Box::new(SharedRecorder(recorder.clone())),
    };

    app.notify("ada@example.com", "deployed");
    app.notify("bob@example.com", "rolled back");

    assert_eq!(
        *recorder.sent.borrow(),
        [
            ("ada@example.com".to_owned(), "deployed".to_owned()),
            ("bob@example.com".to_owned(), "rolled back".to_owned()),
        ],
    );
}
