//! `UseTypeIdent` reads `open` as a contextual keyword: an identifier `open` followed by another
//! identifier, so a type named `open` stays a plain import.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/use_type.md.

use cgp_macro_core::types::attributes::UseTypeIdent;
use syn::parse_str;

/// Each written form with its parsed name, alias, and `open` flag.
// Property: for all forms `[open] Name [as Alias]`, the parsed ident is `Name`, the alias is
//   `Alias`, and `open` is set exactly when the form starts with `open` followed by an identifier.
// Concern: `open` is not a Rust keyword, so a type named `open` could be read as the keyword.
// Handled: the parser takes `open` as the keyword only when another identifier follows it.
#[test]
fn open_is_read_only_before_a_name() {
    let cases: &[(&str, &str, Option<&str>, bool)] = &[
        ("Amount", "Amount", None, false),
        ("open Amount", "Amount", None, true),
        ("open Amount as Money", "Amount", Some("Money"), true),
        // A type named `open`, alone and renamed.
        ("open", "open", None, false),
        ("open as Opened", "open", Some("Opened"), false),
    ];

    for (written, name, alias, open) in cases {
        let parsed: UseTypeIdent = parse_str(written).unwrap();
        assert_eq!(parsed.type_ident, *name, "the name of `{written}`");
        assert_eq!(
            parsed.as_alias.as_ref().map(ToString::to_string).as_deref(),
            *alias,
            "the alias of `{written}`"
        );
        assert_eq!(parsed.open, *open, "whether `{written}` is open");
    }
}
