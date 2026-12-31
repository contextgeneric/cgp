#![doc = include_str!("../README.md")]
#![no_std]
#![warn(missing_docs)]

use proc_macro::TokenStream;

/// Define a `Producer` provider from a function without parameters.
///
/// The provider has the function's name in PascalCase, unless the argument names it. It serves
/// every handler component, and gives the produced value whatever the input is. A function that
/// returns `Result<T, E>`, where `E` is the context's error type, makes the fallible ones, such as
/// `Handler`, fail with its error.
///
/// # Example
///
/// ```rust
/// use cgp::extra::handler::{CanProduce, ProducerComponent};
/// use cgp::prelude::*;
///
/// #[cgp_producer]
/// fn magic_number() -> u64 {
///     42
/// }
///
/// pub struct App;
///
/// delegate_components! {
///     App {
///         ProducerComponent: MagicNumber,
///     }
/// }
///
/// assert_eq!(App.produce(PhantomData::<()>), 42);
/// ```
///
/// The function is synchronous, and has neither generic parameters nor an `impl Trait` as its
/// return type.
///
/// The provider is `pub` whatever the function is, so that a `pub` context can use it. Each type in
/// its output therefore has to be `pub` too. A `pub` type in a private module does not leave that
/// module by this.
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/cgp_producer
#[proc_macro_attribute]
pub fn cgp_producer(attr: TokenStream, body: TokenStream) -> TokenStream {
    cgp_macro_extra_lib::cgp_producer(attr.into(), body.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Define a `Computer` provider from a function, whose parameters are the input.
///
/// The provider has the function's name in PascalCase, unless the argument names it. It also
/// serves the other handler components that the function can reach. An `async` function gives an
/// `AsyncComputer`, and one that returns `Result<T, E>`, where `E` is the context's error type,
/// makes the fallible components, such as `Handler`, fail with its error. A function whose one
/// parameter is a `&str` also serves the components that borrow their input, for the input `str`.
///
/// # Example
///
/// ```rust
/// use cgp::extra::handler::{CanCompute, ComputerComponent};
/// use cgp::prelude::*;
///
/// #[cgp_computer]
/// fn add(a: u64, b: u64) -> u64 {
///     a + b
/// }
///
/// pub struct App;
///
/// delegate_components! {
///     App {
///         ComputerComponent: Add,
///     }
/// }
///
/// assert_eq!(App.compute(PhantomData::<()>, (1, 2)), 3);
/// ```
///
/// The function cannot read the context. Write a provider with `#[cgp_impl]` where it has to.
///
/// The provider is `pub` whatever the function is, so that a `pub` context can use it. Each type in
/// its output therefore has to be `pub` too. A `pub` type in a private module does not leave that
/// module by this.
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/cgp_computer
#[proc_macro_attribute]
pub fn cgp_computer(attr: TokenStream, body: TokenStream) -> TokenStream {
    cgp_macro_extra_lib::cgp_computer(attr.into(), body.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
