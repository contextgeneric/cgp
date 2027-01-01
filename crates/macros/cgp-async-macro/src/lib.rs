#![doc = include_str!("../README.md")]
#![no_std]
#![warn(missing_docs)]

extern crate proc_macro;

use proc_macro::TokenStream;

mod allow_async_fn;

/// Let a trait declare `async fn` methods without a warning.
///
/// Rust warns about an
/// [`async fn` in a public trait](https://blog.rust-lang.org/2023/12/21/async-fn-rpit-in-traits/),
/// since a caller cannot require that its future is `Send`. The macro allows that lint,
/// `async_fn_in_trait`, on the trait, and changes neither a signature nor a body. So no future is
/// boxed, and none is promised to be `Send`, unlike with the macro of the same name in the
/// `async-trait` crate. The page on
/// [`Send` bounds](https://contextgeneric.dev/docs/concepts/send-bounds) shows what to do where a
/// caller needs one.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[async_trait]
/// pub trait CanFetch {
///     async fn fetch(&self, key: &str) -> String;
/// }
/// ```
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/async_trait
#[proc_macro_attribute]
pub fn async_trait(_attr: TokenStream, stream: TokenStream) -> TokenStream {
    allow_async_fn::allow_async_fn(stream.into()).into()
}
