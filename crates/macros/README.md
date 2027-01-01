# CGP macro crates: the procedural macros and their rules

This directory holds the crates that implement CGP's procedural macros. Read the rules below before
changing any of them; the knowledge base's
[implementation documents](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/implementation/README.md)
describe the framework that the macros share, the pipeline of each macro, and what it generates.

## The crates

The macros are split into a shared core, the implementation of each macro, and the thin crates that
export them:

- **`cgp-macro-core`:** the AST types, parsers, visitors, and code-generation helpers the macro
  crates build on. It has no `#[proc_macro]` entrypoints, and it also works outside of a macro, as
  in the unit tests.
- **`cgp-macro-lib`** and **`cgp-macro`:** the implementation of CGP's macros, one module per macro,
  and the crate that exports them. `#[cgp_auto_dispatch]` is among them, since its expansion names
  only `cgp-core`'s items.
- **`cgp-macro-extra-core`**, **`cgp-macro-extra-lib`**, and **`cgp-macro-extra`:** the same three
  layers for the extra macros `#[cgp_computer]` and `#[cgp_producer]`, whose expansions name
  `cgp-extra`'s handler traits, and which lower through `cgp-macro-core`'s AST types.
- **`cgp-async-macro`:** `#[async_trait]`, which allows the lint `async_fn_in_trait` on a trait.
- **`cgp-macro-test-util-lib`** and **`cgp-macro-test-util`:** the snapshot-testing macros, which
  emit the real generated code and pin it as an inline `insta` snapshot; their
  [README](cgp-macro-test-util/README.md) describes them.

## Keep the macros simple

A CGP macro is syntax sugar: a reader should be able to predict what it writes. These rules keep it
that way:

- **Validate only what the desugaring needs.** A check belongs in a macro when the generated code
  would be wrong or impossible without it. Document any other mistake, and let Rust report it.
- **Keep a check small.** One that needs more than 10 to 20 lines stays out. All checks together
  stay below about a fifth of a macro's logic.
- **Do not add special cases.** A rule for one spelling, one type, or one macro's body makes the
  behavior harder to predict, and leads to the next corner case.
- **Do not support `#[cfg]`.** A context chooses its providers by its wiring, which makes
  conditional entries unnecessary.
- **Restore what the macro itself disturbs.** When the generated code changes the meaning of the
  author's signature, as an added argument can, correcting that is part of the desugaring.

## Rules for every macro crate

Every macro parses, builds, and emits code the same way, so its expansion stays hygienic and its
errors stay spanned:

- Parse input by implementing `syn::parse::Parse`; emit code by implementing `quote::ToTokens`.
- Build AST nodes with `parse_internal!`, inside a `syn::Result`-returning function.
- Emit every CGP item through an `exports` marker; add a new item to `export_constructs!`.
- Keep the staged `preprocess` → `eval` → `to_items` pipeline.
- Define a custom keyword with `define_keyword!` and `IsKeyword`.
- Rewrite ASTs with `VisitMut` visitors, never with string manipulation.
- Document a macro in the crate that exports it: what it does, one example that runs as a doctest,
  and the link to its reference page.
- Name `cgp` in the exporting crates by its path alone, as the dev-dependency that the examples use.
  With a version, it would have to be published before them.
- Put parser corner cases and rejection cases in `cgp-macro-tests`, and a macro's expansion snapshot
  in the `cgp-tests` target that owns its feature, following the
  [test suite's rules](../tests/README.md#rules-for-the-test-suite).

## Rules for the generated code

These rules come from defects that several macros shared. Follow them in each change, although parts
of the present code do not yet:

- **Name the trait in a generated call,** as `<T as Trait>::method(..)`. A bare call is ambiguous
  where the author has another trait with a method of that name.
- **Reserve the name of each binding that the macro adds,** as `__value__`. In a pattern, a plain
  `value` means the author's constant of that name where one is in scope.
- **Reserve the name of each type parameter that the macro adds,** as `__Type__`. A parameter with
  the name of the author's associated type hides a trait of that name in the type's own bound, as
  in `type Error: Error`.
- **Do not drop input in silence.** Put what the macro does not read, such as an attribute, on the
  generated code, where Rust judges it. If it has no place there, refuse it at its span when the
  check [stays small](#keep-the-macros-simple), and otherwise document that it has no effect.
  A visitor that replaces an expression gives the new one the `attrs` of the old one.
- **Ask of each copy whether it still means the same.** A parameter's default, `Self`, an attribute,
  or a discriminant can be right on the author's item and wrong on a generated one.
- **Treat lints in one way.** Mark the impls of a derive with `#[automatically_derived]`, but not
  those of an attribute macro, which hold the author's body. Allow `deprecated` on each impl that
  serves a deprecated item. Copy the author's lint levels to each copy of the item, except `expect`,
  which warns on a copy where the lint does not fire.

## Rules for the extra macros

The extra macros reuse `cgp-macro-core` rather than generating input for the core macros:

- Lower through `cgp-macro-core`'s intermediate representation, not by emitting a nested macro call.
- Reuse `cgp-macro-core`'s `exports` markers rather than declaring a duplicate.
- Build each intermediate node with `parse_internal!`.
