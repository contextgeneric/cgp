# CGP test suite: the tests organized by CGP concept

This directory holds the test suite for Context-Generic Programming, organized **by
CGP concept**, such as basic delegation, abstract types, implicit arguments, or namespaces,
rather than by the macro that implements each concept, because a single
macro such as `delegate_components!` serves many concepts at once. This README is
the map of what is here and how to run it, and its
[rules](#rules-for-the-test-suite) are the conventions to follow before adding,
moving, or refactoring a test.

**[Website](https://contextgeneric.dev/) · [Reference](https://contextgeneric.dev/docs/reference/) · [Implementation record](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/implementation/README.md)**

## The crates

The suite is split into two crates, each with a distinct job.

**`cgp-tests`** is the main suite: realistic example code that must compile and
run. Because much of CGP is compile-time wiring, a test here often passes simply
by compiling. It is also where the user-facing macros are exercised end-to-end and
where the canonical macro-expansion snapshots live.

**`cgp-macro-tests`** tests the macro internals directly against `cgp-macro-core`
(the parsers and AST types), and is the home for **rejection cases**, the inputs CGP
refuses during expansion, and for pinning the invalid tokens a macro currently
emits.

**`cgp-no-std-tests`** builds the `cgp` crate for a target without `std`, so a `std` or `alloc` leak
in the dependency tree fails the build. It is `#![no_std]`, uses the macros and the logging
components, and gates the items that need an allocator behind its `alloc` feature.

A fourth category lives in another repository: the **semantic errors**, where each
definition compiles by itself and the error appears only where they meet, such as a
context without a field that its provider reads. They are UI fixtures in
[`cargo-cgp`](https://github.com/contextgeneric/cargo-cgp/blob/main/tests/README.md),
so each is pinned as the readable error the tool renders for it. Any other input that
a macro accepts and whose expansion fails to compile is documented with its macro,
without a fixture. [Adding a failure case](#adding-a-failure-case) says where a new
case belongs.

## How the tests are laid out

Inside `cgp-tests`, each concept is one **integration test target**, which Cargo
compiles as its own crate, and therefore its own coherence scope. A target is an
entrypoint file `tests/<concept>_tests.rs` plus a module directory
`tests/<concept>/` holding one `.rs` file per unit test, each self-contained so the
type-level wiring of one test never leaks into another. `tests/basic_delegation/`
is the reference example of the layout.

The concept targets currently cover: basic delegation, impl-side dependencies,
implicit arguments, higher-order providers, generic components, abstract types,
getters, field access, extensible records, extensible variants, the shape macros,
checking, dispatching, automatic dispatch, namespaces, handlers, monadic handlers,
async and Send bounds, blanket traits, error handling with `#[handle_error]`
(`error_handling`), the logging components with `#[handle_log]` (`logging`), CGP modules
with `#[cgp_module]` (`cgp_modules`), providers chosen at runtime with `#[derive_dyn]`
(`dyn_providers`), components that dispatch on an enum's variants with `#[derive_dispatch]`
(`dispatch_derive`), components that take a trait object of the value with
`#[derive_dyn_dispatch]` (`dyn_dispatch`), builder steps with `#[builder]` and their composites
with `#[cgp_builder]` (`builder_functions`), and expansions beside the names of the author's own
scope, such as in a module without Rust's prelude (`author_scope`). The error backends and their
tests live in the [`cgp-crates`](https://github.com/contextgeneric/cgp-crates) repository.

The library crate's `generated_docs` module denies `missing_docs` while using every macro, so a
generated item that loses its doc line fails the build. The `implicit_arguments` and
`basic_delegation` targets pin where a user's own doc comment lands.

The set grows and subdivides over time. `cgp-macro-tests` follows the same shape, with one target
per part of the macros it checks:

- `ident_with_type_params` and `shape_macro_parsing` for parser corner cases.
- `companion_attrs` for the attributes the data derives copy onto their companion types.
- `builder_parsing` for the parsing that builder steps and composite builders share: a source
  function's return shape, `#[builder]`, the `#[use_builder]` chains with the predicates and
  shared-type bounds they give a composite, and the trait declaration of a method with `mut`
  patterns.
- `derived_names` for the names that the macros derive from the names in their input, over raw and
  non-ASCII names.
- `span_helpers` for the helpers that re-span generated tokens.
- `error_handling_desugar` for how `#[handle_error]` rewrites each magic method, collects the
  bounds, adds the error import, and picks a provider's context type.
- `log_handling_desugar` for how `#[handle_log]` parses and rewrites each magic macro, collects its
  bounds, and composes with `#[handle_error]`.
- `module_types` for how `#[cgp_module]` reads the names a module type's body mentions, infers each
  module type's parameters, and rewrites the module types in the inner items, aliases, functions,
  impl predicates, and builder steps' signatures.
- `use_type_desugar` for how `#[use_type]` parses an `open` import, adds its pin, and rewrites a
  consumer's struct expressions and patterns.
- `field_type_spelling` for how a field type reads when it is in parentheses, in the invisible
  group of a `macro_rules!` fragment, or named by a path.
- `implicit_read` for the getter table that the `#[implicit]` read decision follows.
- `implicit_source` for the decisions on what an `#[implicit]` argument reads from: the forms of
  the attribute, the argument that a source names, the type that has the field, which arguments may
  read from the context together, and the order of the bounds in the `where` clause.
- `partial_delegation` for the impls that forward a record's or an enum's wiring to its builder and
  extractors.
- `dyn_desugar` for which consumer traits `#[derive_dyn]`'s checks accept: each method's receiver,
  generic parameters, and `impl Trait` positions, and the trait's associated items.
- `dispatch_desugar` for `#[derive_dispatch]`'s preprocessing step: the record of each method's
  `#[dispatch]` marker, the trait it returns without the markers, and which rejection a trait with
  several problems gets; and for the walks and `UseDispatch` impl it generates under argument and
  receiver dispatch, with the lifetimes that the walk trait and the `UseDispatch` impl take in
  each walk lifetime case.
- `dispatch_walk` for the parts of the dispatch walk in `cgp-macro-core`'s `types/dispatch/`: the
  specification that the walk reads from a component's traits, the lifetime case that each marked
  input's walk takes, where a signature names the dispatched type, the names of the walk's
  parameters, the trait's bounds rewritten for a variant's payload, the bounds that every item of
  the walk states, the rejections of `validate_dispatch` in each dispatch macro's wording, and a
  plain trait's records, specification, walks, and blanket impl.
- `dyn_dispatch_desugar` for the parts of `#[derive_dyn_dispatch]` that decide something: what the
  markers say of each method's argument, the signature of a dyn method, and how the trait's bounds
  are divided between the dyn-compatible trait and the impls.
- `type_statement_guard` for the component that the guard of a `type Key = Type;` statement is on,
  over each kind of key.
- `replace_self` for the visitor that writes the context in place of `Self`, over a context of each
  kind of type.
- `shape_entries` for the one description of a field that `#[derive(HasField)]`,
  `#[derive(HasFields)]`, the builder, and the shape macros share: the order and the names of the
  entries, the payload of a struct and of a variant, and the patterns that a conversion binds.
- `snapshot_views` for the snapshot macros' `only: [...]` view, which selects by name prefix the
  items of an expansion that a snapshot pins.
- `parser_rejections` and `invalid_expansion` for the failure cases.

## Running the tests

```
cargo nextest run -p cgp-tests                  # the main suite
cargo nextest run -p cgp-macro-tests            # macro internals + rejection cases
cargo nextest run --workspace                   # everything

cargo insta test -p cgp-tests --review          # review snapshot diffs interactively
cargo insta test -p cgp-tests --accept          # accept intended snapshot changes
```

The `no_std` check builds for a target whose sysroot has no `std`, so it fails if any crate in the
tree needs one. Install the target once, then run both paths:

```sh
rustup target add x86_64-unknown-none
cargo check -p cgp-no-std-tests --target x86_64-unknown-none
cargo check -p cgp-no-std-tests --features alloc --target x86_64-unknown-none
```

The first proves that `cgp` with default features needs neither `std` nor `alloc`; the second turns on
the `alloc` feature and compiles the items that need an allocator. A `std` use planted in the
crate fails the first command with "cannot find module or crate `std`".

Many tests assert the exact code a macro generates, through the `snapshot_*!`
macros from `cgp-macro-test-util`: each emits the real generated code into the
module *and* generates a `#[test]` asserting a pretty-printed inline `insta`
snapshot of it. A failing snapshot prints a diff of the generated code, so accept
it with `cargo insta` only after confirming the change is intended. Which target
owns a given macro's snapshot is a convention the [rules](#rules-for-the-test-suite)
below set out.

## Rules for the test suite

Each test sits where its concept's other tests are and states what it checks, so a
reader can find the coverage of a concept in one place:

- Group tests by the CGP concept under test, never by the macro that happens to appear.
- Split a category into finer ones when it grows too large to stay coherent.
- Put each unit test in its own file under the concept directory, self-contained at module scope.
- Open every test file with a brief comment on the behavior it exercises, and link the owning
  implementation document.
- Run the suite with the commands above, and review every `insta` diff before accepting it.

### Snapshots

A macro's expansion is pinned once, in the target that owns its feature:

- Snapshot a macro only in the concept target that owns its feature; keep the snapshot inline.
- Invoke a macro plainly when it is incidental scaffolding; the owning target already pins its
  expansion.

### Adding a failure case

The kind of failure decides where a new case goes:

- Put an input the macro rejects in `cgp-macro-tests` with `assert_macro_rejects`.
- Put a semantic error in a `cargo-cgp` UI fixture, filed under its error class, and catalog the
  class in the knowledge base's
  [error catalog](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/README.md).
  [What the tool is for](https://github.com/contextgeneric/cargo-cgp/blob/main/AGENTS.md#what-the-tool-is-for)
  has the question that decides it.
- Document any other accepted input whose expansion fails to compile with its macro, in the
  knowledge base's
  [construct reference](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/reference/README.md),
  and add no fixture for it. The macro gets a check only within
  [the limit on checks](../macros/README.md#keep-the-macros-simple).
- Put a pin on the exact invalid tokens in the `invalid_expansion` target of `cgp-macro-tests`.
- Check the post-codegen behavior in `cargo-cgp`'s UI suite when a construct change alters an accepted
  input or an expansion.
