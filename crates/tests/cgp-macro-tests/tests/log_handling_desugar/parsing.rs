//! `LogMacroArgs::parse` reads a magic macro's target, level, fields, and message, splitting the
//! fields from the message at the first `;` outside any group.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/handle_log.md.

use cgp_macro_core::types::attributes::{LogFieldKind, LogMacroArgs, LogMacroLevel};
use proc_macro2::{Span, TokenStream};
use quote::ToTokens;

/// A parsed call as text: the target, the level, each field as `(key, kind, value)`, and the
/// message.
#[derive(Debug, PartialEq)]
struct Parsed {
    target: Option<String>,
    level: Option<String>,
    fields: Vec<(String, LogFieldKind, String)>,
    message: String,
}

fn parse(level: LogMacroLevel, tokens: &str) -> syn::Result<Parsed> {
    let tokens: TokenStream = tokens.parse().unwrap();
    let args = LogMacroArgs::parse(level, tokens, Span::call_site())?;
    Ok(Parsed {
        target: args.target.map(|target| target.value()),
        level: args.level.map(|level| level.to_token_stream().to_string()),
        fields: args
            .fields
            .iter()
            .map(|field| {
                (
                    field.key.to_string(),
                    field.kind,
                    field.value.to_token_stream().to_string(),
                )
            })
            .collect(),
        message: args.message.to_token_stream().to_string(),
    })
}

/// `tokens` re-printed as token text.
fn text(tokens: &str) -> String {
    tokens.parse::<TokenStream>().unwrap().to_string()
}

fn field(key: &str, kind: LogFieldKind, value: &str) -> (String, LogFieldKind, String) {
    (key.to_owned(), kind, text(value))
}

fn rejection(level: LogMacroLevel, tokens: &str) -> String {
    match parse(level, tokens) {
        Ok(parsed) => panic!("expected `{tokens}` to be rejected, but it parsed as {parsed:?}"),
        Err(error) => error.to_string(),
    }
}

// Property: for every field form the grammar lists, `key = expr`, `key = %expr`, `key = ?expr`,
// `%key`, and `?key`, the parser gives the key, the recording kind, and the value expression, with
// the shorthands' value being the key itself; the fields keep their written order.
#[test]
fn every_field_form_parses_in_order() {
    let parsed = parse(
        LogMacroLevel::Info,
        r#"user_id = id, peer = %addr, request = ?req, %peer, ?request; "Hello, {}!", name"#,
    )
    .unwrap();

    assert_eq!(
        parsed,
        Parsed {
            target: None,
            level: None,
            fields: vec![
                field("user_id", LogFieldKind::Value, "id"),
                field("peer", LogFieldKind::Display, "addr"),
                field("request", LogFieldKind::Debug, "req"),
                field("peer", LogFieldKind::Display, "peer"),
                field("request", LogFieldKind::Debug, "request"),
            ],
            message: text(r#""Hello, {}!", name"#),
        }
    );
}

// Property: a call without a `;` has no fields, and all its tokens form the message.
#[test]
fn call_without_fields_is_all_message() {
    let parsed = parse(LogMacroLevel::Warn, r#""Hello, {}!", name"#).unwrap();

    assert_eq!(parsed.fields, vec![]);
    assert_eq!(parsed.message, text(r#""Hello, {}!", name"#));
}

// Property: an optional `target: "…",` comes first, with and without fields, and a field named
// `target`, written with `=`, stays a field.
#[test]
fn target_comes_first_and_a_field_may_be_named_target() {
    let with_fields = parse(
        LogMacroLevel::Debug,
        r#"target: "app::db", rows = 3; "done""#,
    )
    .unwrap();
    assert_eq!(with_fields.target.as_deref(), Some("app::db"));
    assert_eq!(
        with_fields.fields,
        vec![field("rows", LogFieldKind::Value, "3")]
    );

    let without_fields = parse(LogMacroLevel::Debug, r#"target: "app::db", "done {}", 1"#).unwrap();
    assert_eq!(without_fields.target.as_deref(), Some("app::db"));
    assert_eq!(without_fields.message, text(r#""done {}", 1"#));

    let field_named_target = parse(LogMacroLevel::Debug, r#"target = 5; "done""#).unwrap();
    assert_eq!(field_named_target.target, None);
    assert_eq!(
        field_named_target.fields,
        vec![field("target", LogFieldKind::Value, "5")]
    );
}

// Property: `log_any_level!` takes its level after the optional target and before the fields or
// the message, and the other macros take none.
#[test]
fn any_level_takes_its_level_after_the_target() {
    let with_fields = parse(
        LogMacroLevel::Any,
        r#"level, status = 404u16; "at runtime""#,
    )
    .unwrap();
    assert_eq!(with_fields.level.as_deref(), Some("level"));
    assert_eq!(
        with_fields.fields,
        vec![field("status", LogFieldKind::Value, "404u16")]
    );

    let with_target = parse(
        LogMacroLevel::Any,
        r#"target: "t", self.level(), "at {}", 1"#,
    )
    .unwrap();
    assert_eq!(with_target.target.as_deref(), Some("t"));
    assert_eq!(with_target.level, Some(text("self.level()")));
    assert_eq!(with_target.message, text(r#""at {}", 1"#));

    let static_level = parse(LogMacroLevel::Error, r#""failed""#).unwrap();
    assert_eq!(static_level.level, None);
}

// Property: the split happens at the first `;` outside any group, so a `;` inside a string literal,
// a closure's block, or a block argument stays in its field or argument.
// Concern: a split at any `;` would cut `"a; b"` or `{ x; x + 1 }` in two.
// Handled: `split_at_semicolon` looks only at the top-level token trees, where a group and a
// literal are each one tree.
#[test]
fn semicolons_inside_groups_and_literals_do_not_split() {
    let parsed = parse(
        LogMacroLevel::Info,
        r#"label = "a; b", f = |x: u32| { x; x + 1 }; "block {}", { let y = 1; y }"#,
    )
    .unwrap();

    assert_eq!(
        parsed.fields,
        vec![
            field("label", LogFieldKind::Value, r#""a; b""#),
            field("f", LogFieldKind::Value, "|x: u32| { x; x + 1 }"),
        ]
    );
    assert_eq!(parsed.message, text(r#""block {}", { let y = 1; y }"#));
}

// Property: a raw identifier's key is recorded without its `r#`, and the shorthand's value keeps
// the raw identifier, which names the variable.
#[test]
fn raw_keys_lose_their_prefix() {
    let parsed = parse(LogMacroLevel::Info, r#"r#type = 1, %r#match; "m""#).unwrap();

    assert_eq!(
        parsed.fields,
        vec![
            field("type", LogFieldKind::Value, "1"),
            field("match", LogFieldKind::Display, "r#match"),
        ]
    );
}

// Property: each malformed call the grammar excludes is rejected with a message naming what is
// missing or wrong.
// Concern: a call with a `;` that stops after its target or its level, as `log_any_level!(level;
// "m")`, was reported as lacking a message, though its message follows the `;`.
// Handled: `parse_head` takes a `HeadEnd`, which names the empty field list when the head ends at a
// `;`.
#[test]
fn malformed_calls_are_rejected() {
    let cases = [
        (
            LogMacroLevel::Info,
            r#"user_id id; "m""#,
            "expected `=` after the field key `user_id`; write `user_id = user_id`, `%user_id`, or `?user_id`",
        ),
        (
            LogMacroLevel::Info,
            r#"user_id; "m""#,
            "expected `=` after the field key `user_id`; write `user_id = user_id`, `%user_id`, or `?user_id`",
        ),
        (
            LogMacroLevel::Info,
            r#"1 = 2; "m""#,
            "expected a field: `key = value`, `key = %value`, `key = ?value`, `%key`, or `?key`",
        ),
        (
            LogMacroLevel::Info,
            r#"; "m""#,
            "`log_info!` has no fields before this `;`; omit the `;` for a call without fields",
        ),
        (
            LogMacroLevel::Info,
            "k = 1;",
            "`log_info!` needs a message: a format string and its arguments",
        ),
        (
            LogMacroLevel::Trace,
            "",
            "`log_trace!` needs a message: a format string and its arguments",
        ),
        (
            LogMacroLevel::Info,
            "k = 1; name",
            "`log_info!` expects its message to start with a string literal",
        ),
        (
            LogMacroLevel::Warn,
            r#"target: app, "m""#,
            "`log_warn!` expects its target to be a string literal",
        ),
        (
            LogMacroLevel::Warn,
            r#"target: "app""#,
            "`log_warn!` needs a message after its target: a format string and its arguments",
        ),
        (
            LogMacroLevel::Any,
            "",
            "`log_any_level!` needs a level of type `AnyLogLevel` before its message",
        ),
        (
            LogMacroLevel::Any,
            "level",
            "`log_any_level!` needs a message after its level: a format string and its arguments",
        ),
        (
            LogMacroLevel::Any,
            r#"level; "m""#,
            "`log_any_level!` has no fields before this `;`; omit the `;` for a call without fields",
        ),
        (
            LogMacroLevel::Info,
            r#"target: "app"; "m""#,
            "`log_info!` has no fields before this `;`; omit the `;` for a call without fields",
        ),
    ];

    for (level, tokens, message) in cases {
        assert_eq!(rejection(level, tokens), message, "rejection of `{tokens}`");
    }
}
