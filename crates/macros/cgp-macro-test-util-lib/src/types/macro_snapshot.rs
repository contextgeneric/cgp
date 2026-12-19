use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::token::Comma;
use syn::{Ident, LitStr, braced, parenthesized};

use crate::functions::{pretty_format, pretty_format_view};
use crate::types::SnapshotView;

/// The test name, the identifier the snapshot is bound to, the optional view, and the assertion,
/// written `test_name(output) { … }` or `test_name(output, only: ["__CgpDispatch"]) { … }`.
pub struct MacroSnapshot {
    /// The generated test's name.
    pub test_name: Ident,
    /// The identifier the snapshot string is bound to.
    pub arg_ident: Ident,
    /// The part of the expansion the snapshot pins, or `None` for the whole expansion. The
    /// expansion itself is emitted whole either way.
    pub view: Option<SnapshotView>,
    /// The assertion that checks the snapshot.
    pub expr: TokenStream,
}

impl MacroSnapshot {
    /// Wraps the generated code and a test that pins its formatted form, or the formatted form of
    /// the items its view selects.
    pub fn wrap_output(&self, output: TokenStream) -> syn::Result<TokenStream> {
        let Self {
            test_name,
            arg_ident,
            view,
            expr,
        } = self;

        let output_string = match view {
            Some(view) => pretty_format_view(output.clone(), &view.prefixes)?,
            None => pretty_format(output.clone())?,
        };
        let output_literal = LitStr::new(&output_string, output.span());

        let out = quote! {
            #output

            #[test]
            fn #test_name() {
                let #arg_ident = #output_literal;

                #expr
            }
        };

        Ok(out)
    }
}

impl Parse for MacroSnapshot {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let test_name = input.parse()?;

        let (arg_ident, view) = {
            let arg_body;
            parenthesized!(arg_body in input);
            let arg_ident = arg_body.parse()?;

            let view = if arg_body.is_empty() {
                None
            } else {
                let _: Comma = arg_body.parse()?;
                Some(arg_body.parse()?)
            };

            (arg_ident, view)
        };

        let expr = {
            let expr_body;
            braced!(expr_body in input);
            expr_body.parse()?
        };

        Ok(MacroSnapshot {
            test_name,
            arg_ident,
            view,
            expr,
        })
    }
}
