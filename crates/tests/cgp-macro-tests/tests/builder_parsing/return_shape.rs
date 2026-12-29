//! `ReturnShape::parse` splits a source function's return type into the value a builder step
//! inserts and its wrapper.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/builder_functions.md.

use cgp_macro_core::types::builder::ReturnShape;
use quote::ToTokens;
use syn::{ReturnType, Type, parse_quote};

fn compact(tokens: impl ToTokens) -> String {
    tokens.to_token_stream().to_string().replace(' ', "")
}

/// The shape as `plain <success>` or `fallible <success> <error>`, without whitespace.
fn describe(output: ReturnType) -> Result<String, String> {
    match ReturnShape::parse(&output) {
        Ok(ReturnShape::Plain { success }) => Ok(format!("plain {}", compact(success))),
        Ok(ReturnShape::Fallible { success, error, .. }) => {
            Ok(format!("fallible {} {}", compact(success), compact(error)))
        }
        Err(error) => Err(error.to_string()),
    }
}

// Property: the postcondition of ReturnShape::parse, on each class of return type: a plain path,
//   a `Result<T, E>`, a qualified `Result`, a `Result` whose success is itself generic, a
//   non-path type, and a `Result` with one argument.
#[test]
fn return_shape_classifies_each_kind_of_return_type() {
    let cases: [(ReturnType, Result<&str, &str>); 7] = [
        (parse_quote!(-> Config), Ok("plain Config")),
        (
            parse_quote!(-> Result<Config, Error>),
            Ok("fallible Config Error"),
        ),
        (
            parse_quote!(-> core::result::Result<Config, std::io::Error>),
            Ok("fallible Config std::io::Error"),
        ),
        (
            parse_quote!(-> Result<Option<Config>, Error>),
            Ok("fallible Option<Config> Error"),
        ),
        (parse_quote!(-> (Config, u32)), Ok("plain (Config,u32)")),
        (parse_quote!(-> &'static str), Ok("plain &'staticstr")),
        (
            parse_quote!(-> anyhow::Result<Config>),
            Err(
                "a builder step reads a `Result` return type as `Result<T, E>`; write both \
                 type arguments, since an alias such as `anyhow::Result<T>` hides the error type",
            ),
        ),
    ];

    for (output, expected) in cases {
        let input = compact(&output);
        assert_eq!(
            describe(output),
            expected.map(str::to_owned).map_err(str::to_owned),
            "the shape of `{input}`",
        );
    }
}

// Property: a function without a return type lacks a value to insert, so the parse fails.
#[test]
fn return_shape_rejects_a_missing_return_type() {
    assert!(describe(ReturnType::Default).is_err());
}

// Property: the postcondition of with_success: for all shapes and types t, with_success(t) wraps
//   t as the shape wraps its success, with the source's own path to `Result`.
#[test]
fn with_success_keeps_the_wrapper() {
    let output: Type = parse_quote!(Self::Output);

    let plain = ReturnShape::parse(&parse_quote!(-> Config)).unwrap();
    let fallible = ReturnShape::parse(&parse_quote!(-> Result<Config, Error>)).unwrap();

    assert_eq!(compact(plain.with_success(output.clone())), "Self::Output");
    assert_eq!(
        compact(fallible.with_success(output.clone())),
        "Result<Self::Output,Error>"
    );

    // A qualified `Result` keeps its path, so an alias named `Result` in the user's module cannot
    // capture the step's return type.
    let qualified =
        ReturnShape::parse(&parse_quote!(-> core::result::Result<Config, Error>)).unwrap();
    assert_eq!(
        compact(qualified.with_success(output)),
        "core::result::Result<Self::Output,Error>"
    );
}
