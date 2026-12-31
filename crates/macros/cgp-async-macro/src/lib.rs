#![doc = include_str!("../README.md")]
#![no_std]
#![warn(missing_docs)]

extern crate proc_macro;

use proc_macro::TokenStream;

mod allow_async_fn;

/**
    The `#[async_trait]` macro lets a trait declare `async fn` methods without a
    warning.

    Rust accepts an
    [`async fn` in a trait](https://blog.rust-lang.org/2023/12/21/async-fn-rpit-in-traits/),
    and warns about it in a public trait with the lint `async_fn_in_trait`. The
    macro allows that lint on the trait, and changes nothing else: neither a
    signature nor a default body. On any other item, such as an `impl`, it has
    no effect.

    The lint warns because a caller cannot require that the future of such a
    method is `Send`, and the macro does not promise that either. In this it
    differs from the macro of the same name in the `async-trait` crate, which
    boxes each future as a `Send` one. The page on
    [`Send` bounds](https://contextgeneric.dev/docs/concepts/send-bounds)
    shows what to do where a caller needs the bound.

    ## Example

    The trait

    ```rust,ignore
    #[async_trait]
    pub trait CanRun {
        async fn run(&self);
    }
    ```

    expands to:

    ```rust,ignore
    #[allow(async_fn_in_trait)]
    pub trait CanRun {
        async fn run(&self);
    }
    ```
*/
#[proc_macro_attribute]
pub fn async_trait(_attr: TokenStream, stream: TokenStream) -> TokenStream {
    allow_async_fn::allow_async_fn(stream.into()).into()
}
