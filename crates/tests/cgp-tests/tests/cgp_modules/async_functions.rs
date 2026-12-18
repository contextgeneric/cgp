//! `#[async_trait]` on a module reaches both traits and both impls, so its `async fn`s become
//! methods returning `impl Future`. The attribute is copied into the module, so the body imports
//! `async_trait`.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_module]
#[async_trait]
pub mod fetches {
    use cgp::prelude::async_trait;

    /// Fetches the context's count through the private helper.
    pub async fn fetch_count(&self, #[implicit] count: u32) -> u32 {
        self.double(count).await
    }

    async fn double(&self, value: u32) -> u32 {
        value * 2
    }
}

#[derive(HasField)]
pub struct App {
    pub count: u32,
}

// Property: an `async fn` of a module, public or private, returns a future of its body's result.
// Relies on: `#[async_trait]`'s rewrite of each `async fn`, which the `async_and_send` target
//   covers.
// Reaches: the public function awaits the private one, so a method of each trait runs.
#[test]
fn async_module_functions_return_futures() {
    let app = App { count: 21 };
    assert_eq!(futures::executor::block_on(app.fetch_count()), 42);
}
