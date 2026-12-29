//! `builder_signature_and_call` derives a builder step's signature and its call of the source
//! function from the source's receiver and arguments.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/builder_functions.md.

use cgp_macro_core::types::cgp_fn::{SourceReceiver, builder_signature_and_call};
use quote::ToTokens;
use syn::{Ident, Signature, parse_quote};

fn compact(tokens: impl ToTokens) -> String {
    tokens.to_token_stream().to_string().replace(' ', "")
}

/// The step's signature, receiver, and call, or the error message.
fn step(source: Signature, method: &str) -> Result<(String, SourceReceiver, String), String> {
    let method = Ident::new(method, proc_macro2::Span::call_site());

    builder_signature_and_call(&source, &method, &parse_quote!(LoadConfig))
        .map(|step| (compact(&step.sig), step.receiver, compact(&step.call)))
        .map_err(|error| error.to_string())
}

// Property: the postcondition of builder_signature_and_call, for each receiver class: `&self`
//   calls with `&__context__`, `&mut self` with `&mut __context__`, and a source without a
//   receiver calls without a context. Each step renames the explicit arguments in order, and
//   takes `self` by value unless it is an initializer.
#[test]
fn step_call_follows_the_source_receiver() {
    assert_eq!(
        step(
            parse_quote!(fn load_config(&self, text: &str, size: u32) -> Config),
            "build_config"
        ),
        Ok((
            "fnbuild_config(self,__arg0__:&str,__arg1__:u32)->Config".to_owned(),
            SourceReceiver::Shared,
            "<__Context__asLoadConfig>::load_config(&__context__,__arg0__,__arg1__)".to_owned(),
        )),
    );
    assert_eq!(
        step(
            parse_quote!(fn load_config(&mut self) -> Config),
            "build_config"
        ),
        Ok((
            "fnbuild_config(self)->Config".to_owned(),
            SourceReceiver::Exclusive,
            "<__Context__asLoadConfig>::load_config(&mut__context__)".to_owned(),
        )),
    );
    assert_eq!(
        step(
            parse_quote!(fn load_config(text: &str) -> Config),
            "init_config"
        ),
        Ok((
            "fninit_config(__arg0__:&str)->Config".to_owned(),
            SourceReceiver::Initializer,
            "<__Context__asLoadConfig>::load_config(__arg0__)".to_owned(),
        )),
    );
}

// Concern: a source argument written as a pattern, such as `(a, b): (u32, u32)` or `mut n: u32`,
//   cannot be repeated in the step's call.
// Handled: the step names each argument `__argN__` and passes it whole to the source, whose own
//   pattern then binds.
#[test]
fn step_call_renames_pattern_arguments() {
    assert_eq!(
        step(
            parse_quote!(fn load_config(&self, (a, b): (u32, u32), mut n: u32) -> Config),
            "build_config",
        )
        .map(|(sig, _, call)| (sig, call)),
        Ok((
            "fnbuild_config(self,__arg0__:(u32,u32),__arg1__:u32)->Config".to_owned(),
            "<__Context__asLoadConfig>::load_config(&__context__,__arg0__,__arg1__)".to_owned(),
        )),
    );
}

// Property: the error partition of builder_signature_and_call: a consuming receiver, a typed
//   receiver, and a method named like its source each have their own message.
#[test]
fn step_call_rejects_each_excluded_source() {
    assert_eq!(
        step(parse_quote!(fn load_config(self) -> Config), "build_config").err(),
        Some(
            "a builder step's source takes `&self` or `&mut self`, since a source that takes \
             `self` would consume the partial record before the step inserts its value"
                .to_owned()
        ),
    );
    assert_eq!(
        step(
            parse_quote!(fn load_config(self: Box<Self>) -> Config),
            "build_config"
        )
        .err(),
        Some(
            "a builder step's source takes `&self`, `&mut self`, or no receiver; a typed \
             receiver such as `self: Box<Self>` is not supported"
                .to_owned()
        ),
    );
    assert_eq!(
        step(parse_quote!(fn load_config(&self) -> Config), "load_config").err(),
        Some(
            "the builder method `load_config` takes the name of its source function, which \
             would make a call to `load_config` ambiguous; name the builder method differently, \
             as in `build_load_config`"
                .to_owned()
        ),
    );
}
