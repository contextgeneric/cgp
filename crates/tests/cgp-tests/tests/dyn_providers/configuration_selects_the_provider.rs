//! A context calls the provider that its configuration stores in a field, through `UseDyn`, with
//! each provider reading its own fields from the context.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use std::sync::Arc;

use cgp::core::component::{AsDyn, UseDyn};
use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;

#[cgp_component(Notifier)]
#[derive_dyn]
#[use_type(HasErrorType.Error)]
pub trait CanNotify {
    fn notify(&self, recipient: &str, message: &str) -> Result<String, Error>;
}

#[cgp_impl(new NotifyByEmail)]
#[uses(CanRaiseError<String>)]
#[use_type(HasErrorType.Error)]
impl Notifier {
    fn notify(
        &self,
        #[implicit] smtp_relay: &str,
        recipient: &str,
        message: &str,
    ) -> Result<String, Error> {
        if !recipient.contains('@') {
            return Err(Self::raise_error(format!(
                "`{recipient}` is not an email address"
            )));
        }

        Ok(format!("email via {smtp_relay} to {recipient}: {message}"))
    }
}

#[cgp_impl(new NotifyBySlack)]
#[use_type(HasErrorType.Error)]
impl Notifier {
    fn notify(
        &self,
        #[implicit] slack_channel: &str,
        recipient: &str,
        message: &str,
    ) -> Result<String, Error> {
        Ok(format!(
            "slack in {slack_channel} to @{recipient}: {message}"
        ))
    }
}

#[derive(HasField)]
pub struct App {
    pub smtp_relay: String,
    pub slack_channel: String,
    pub notifier: Arc<dyn DynNotifier<App> + Send + Sync>,
}

delegate_components! {
    App {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseType<String>,
        @ErrorRaiserComponent.String: RaiseFrom,
        NotifierComponent: UseDyn<Symbol!("notifier")>,
    }
}

check_components! {
    App {
        NotifierComponent,
    }
}

pub fn notifier_from_config(kind: &str) -> Option<Arc<dyn DynNotifier<App> + Send + Sync>> {
    match kind {
        "email" => Some(Arc::new(AsDyn::<NotifyByEmail>::new())),
        "slack" => Some(Arc::new(AsDyn::<NotifyBySlack>::new())),
        _ => None,
    }
}

fn app_with(kind: &str) -> App {
    App {
        smtp_relay: "smtp.example.com".to_owned(),
        slack_channel: "#ops".to_owned(),
        notifier: notifier_from_config(kind).unwrap(),
    }
}

// Property: for all contexts c wired `UseDyn<Tag>` over a field holding `AsDyn<P>`, every call
//   `c.notify(r, m)` returns what `P` returns for c, r, and m.
// Relies on: `AsDyn<P>`'s impl, which calls `P`, and `Arc`'s `Deref`.
// Inputs: two providers chosen from configuration, an `Arc<dyn … + Send + Sync>` field, and a
//   recipient that only the email provider rejects, so the result tells the providers apart.
#[test]
fn the_configured_provider_answers_each_call() {
    let email = app_with("email");
    assert_eq!(
        email.notify("ada@example.com", "deployed"),
        Ok("email via smtp.example.com to ada@example.com: deployed".to_owned()),
    );
    assert_eq!(
        email.notify("ada", "deployed"),
        Err("`ada` is not an email address".to_owned()),
    );

    let slack = app_with("slack");
    assert_eq!(
        slack.notify("ada", "deployed"),
        Ok("slack in #ops to @ada: deployed".to_owned()),
    );
}
