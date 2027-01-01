//! An `async fn` under the `async-trait` crate's default form returns a `Send` future through
//! `UseDyn`, for a `Sync` context whose field holds a `Send + Sync` dyn value.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use cgp::core::component::{AsDyn, UseDyn};
use cgp::prelude::*;
use futures::executor::block_on;

#[cgp_component(StatusFetcher)]
#[derive_dyn]
#[async_trait::async_trait]
#[extend(Sync)]
pub trait CanFetchStatus {
    async fn fetch_status(&self, service: &str) -> String;
}

#[cgp_impl(new FetchStatusUp)]
#[async_trait::async_trait]
#[uses(Sync)]
impl StatusFetcher {
    async fn fetch_status(&self, service: &str) -> String {
        format!("{service}: up")
    }
}

#[derive(HasField)]
pub struct Monitor {
    pub status_fetcher: Box<dyn DynStatusFetcher<Monitor> + Send + Sync>,
}

delegate_components! {
    Monitor {
        StatusFetcherComponent: UseDyn<Symbol!("status_fetcher")>,
    }
}

fn require_send<T: Send>(value: T) -> T {
    value
}

// Property: for all `Sync` contexts c wired `UseDyn<Tag>` over a field holding a
//   `dyn … + Send + Sync` value, the future of `c.fetch_status(s)` is `Send` and resolves to the
//   stored provider's answer.
// Relies on: `AsDyn<P>: Send + Sync` (`as_dyn_is_send_and_sync.rs`); the `async-trait` crate's
//   `Send` form, copied onto the dyn-compatible trait and both impls, which boxes each future.
// Inputs: a provider stored as `AsDyn<P>` in a `Box<dyn … + Send + Sync>` field.
#[test]
fn the_future_through_use_dyn_is_send() {
    let monitor = Monitor {
        status_fetcher: Box::new(AsDyn::<FetchStatusUp>::new()),
    };

    let status = block_on(require_send(monitor.fetch_status("db")));

    assert_eq!(status, "db: up");
}
