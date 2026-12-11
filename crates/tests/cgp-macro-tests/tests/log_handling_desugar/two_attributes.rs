//! `#[handle_log]` and `#[handle_error]` on one function: `#[cgp_fn]` and `#[cgp_impl]` run the log
//! pass first, whichever order the attributes are written in.

use proc_macro2::TokenStream;
use quote::quote;

/// The expansion of `#[cgp_fn]` on `run` with `attributes` and `body`.
fn cgp_fn(attributes: TokenStream, body: TokenStream) -> String {
    cgp_macro_lib::cgp_fn(
        quote!(),
        quote! {
            #attributes
            pub fn run(&self, input: Result<u32, Error>) -> Result<u32, Error> #body
        },
    )
    .unwrap_or_else(|error| panic!("expansion failed: {error}"))
    .to_string()
}

// Property: for both orders of the two attributes, a function whose log call holds a magic method
// gets both rewrites and both sets of bounds, and the two orders give the same expansion.
// Concern: a pass of `#[handle_error]` before the log pass would meet `.wrap_error` inside the
// unparsed `log_info!` body, whose `;` does not parse as expressions, and reject it.
// Handled: both hosts run the `#[handle_log]` pass first, so `#[handle_error]` sees the rewritten
// block, whose fields are ordinary expressions.
#[test]
fn both_orders_give_both_rewrites() {
    let body = quote!({
        log_info!(parsed = input.wrap_error("in a field")?; "parsed");
        Ok(1)
    });

    let log_first = cgp_fn(quote!(#[handle_log] #[handle_error]), body.clone());
    let error_first = cgp_fn(quote!(#[handle_error] #[handle_log]), body);

    assert_eq!(
        log_first, error_first,
        "the attribute order does not matter"
    );
    for (rewritten, written) in [("CanWrapError", ". wrap_error"), ("CanLog", "log_info !")] {
        assert!(
            log_first.contains(rewritten) && !log_first.contains(written),
            "`{written}` becomes a call of `{rewritten}`: {log_first}",
        );
    }
    assert!(
        log_first.contains("CanFilterLog"),
        "the log pass adds its filter bound: {log_first}"
    );
}

// Property: `#[cgp_impl]` takes `#[handle_log]` beside `#[handle_error]` in either order, with the
// same expansion.
#[test]
fn provider_takes_both_attributes_in_either_order() {
    let provider = |attributes: TokenStream| {
        cgp_macro_lib::cgp_impl(
            quote!(new Run),
            quote! {
                #attributes
                impl Runner {
                    fn run(&self, input: Result<u32, Error>) -> Result<u32, Error> {
                        log_warn!(parsed = input.wrap_error("in a field")?; "parsed");
                        Ok(1)
                    }
                }
            },
        )
        .unwrap_or_else(|error| panic!("expansion failed: {error}"))
        .to_string()
    };

    let log_first = provider(quote!(#[handle_log] #[handle_error]));
    let error_first = provider(quote!(#[handle_error] #[handle_log]));

    assert_eq!(
        log_first, error_first,
        "the attribute order does not matter"
    );
    assert!(
        log_first.contains("CanLog") && !log_first.contains("log_warn !"),
        "the provider's log call is rewritten: {log_first}",
    );
}
