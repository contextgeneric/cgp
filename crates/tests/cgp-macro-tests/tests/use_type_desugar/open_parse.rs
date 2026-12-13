//! `UseTypeIdent` reads `open` as a contextual keyword: an identifier `open` followed by another
//! identifier, so a type named `open` stays a plain import; an open name takes its own arguments.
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

/// Each open name with arguments, with its parsed name, arguments, and alias.
// Property: for all forms `open Name<Args> [as Alias]`, the parsed ident is `Name`, the arguments
//   are `Args` in order, and the alias is `Alias`; a name without `<` has no arguments.
// Inputs: one argument, two with a renaming, a nested argument, a const argument, a lifetime and a
//   binding, and an open name without arguments. The property covers every argument kind, as the
//   author's answer gives: an open import can name a hand-written trait's associated type, so the
//   parser keeps a lifetime and a binding for rustc to judge at the pin.
#[test]
fn open_name_takes_its_own_arguments() {
    let cases: &[(&str, &str, Option<&str>, Option<&str>)] = &[
        ("open Tagged<V>", "Tagged", Some("< V >"), None),
        (
            "open Tagged<u8, V> as Bytes",
            "Tagged",
            Some("< u8 , V >"),
            Some("Bytes"),
        ),
        (
            "open Tagged<Vec<u8>>",
            "Tagged",
            Some("< Vec < u8 > >"),
            None,
        ),
        // A const argument, which a module type's own const parameter takes.
        ("open Tagged<3>", "Tagged", Some("< 3 >"), None),
        ("open Tagged<'static>", "Tagged", Some("< 'static >"), None),
        (
            "open Tagged<Item = u8>",
            "Tagged",
            Some("< Item = u8 >"),
            None,
        ),
        ("open Amount", "Amount", None, None),
    ];

    for (written, name, args, alias) in cases {
        let parsed: UseTypeIdent = parse_str(written).unwrap();
        assert_eq!(parsed.type_ident, *name, "the name of `{written}`");
        assert_eq!(
            parsed
                .args
                .as_ref()
                .map(|args| quote::ToTokens::to_token_stream(args).to_string())
                .as_deref(),
            *args,
            "the arguments of `{written}`"
        );
        assert_eq!(
            parsed.as_alias.as_ref().map(ToString::to_string).as_deref(),
            *alias,
            "the alias of `{written}`"
        );
        assert!(parsed.open, "`{written}` is open");
    }
}
