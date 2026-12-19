# cgp-macro-test-util: snapshot-testing macros for the CGP macros

**The macros that pin the code the CGP procedural macros generate, as inline `insta` snapshots.**

**[Website](https://contextgeneric.dev/) · [Reference](https://contextgeneric.dev/docs/reference/) · [Implementation record](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/implementation/entrypoints/snapshot_macros.md)**

The procedural macros of [Context-Generic Programming (CGP)](https://contextgeneric.dev/) generate
the traits and impls behind its pluggable trait implementations, and CGP's own test suite pins that
generated code with the `snapshot_*!` macros this crate provides. Each one emits the real generated
code into the surrounding module, exactly as the underlying CGP macro would, so the traits, structs,
and impls stay live and the rest of the module can still wire them and assert their behavior at run
time. It also generates a `#[test]` that compares a pretty-printed copy of the same code with an
inline [`insta`](https://insta.rs) snapshot. Adding or removing a snapshot therefore changes only
that comparison, never what compiles or runs.

Two documents cover what this README leaves out. The
[implementation document](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/implementation/entrypoints/snapshot_macros.md)
in the knowledge base explains how the macros are built and what an invocation expands to. The
[test suite's rules](https://github.com/contextgeneric/cgp/blob/main/crates/tests/README.md#snapshots)
say *when* to snapshot: a macro's expansion is pinned only in the concept target that owns that
macro's feature, and written plainly everywhere else.

## Crate layout

This is the proc-macro crate, a thin shell: every macro forwards to
[`cgp-macro-test-util-lib`](https://crates.io/crates/cgp-macro-test-util-lib), a normal library
crate, so the logic can be unit-tested without the `proc-macro = true` restriction.

```text
cgp-macro-test-util/         # proc-macro entry points (#[proc_macro] fns)
└── cgp-macro-test-util-lib/ # the actual implementation
    ├── entrypoints/         # one function per macro
    ├── types/               # parsers (syn `Parse` impls), MacroSnapshot, SnapshotView
    └── functions/           # parse_attribute, pretty_format, select_items
```

The implementation calls the real macro logic in `cgp-macro-lib` and `cgp-macro-extra-lib`, not a
copy of it, so a snapshot shows what the production macros generate.

## Available macros

| Snapshot macro              | Wraps                 |
| --------------------------- | --------------------- |
| `snapshot_cgp_component!`   | `#[cgp_component]`    |
| `snapshot_cgp_impl!`        | `#[cgp_impl]`         |
| `snapshot_cgp_provider!`    | `#[cgp_provider]`     |
| `snapshot_cgp_new_provider!`| `#[cgp_new_provider]` |
| `snapshot_cgp_auto_getter!` | `#[cgp_auto_getter]`  |
| `snapshot_cgp_getter!`      | `#[cgp_getter]`       |
| `snapshot_cgp_fn!`          | `#[cgp_fn]`           |
| `snapshot_cgp_builder!`     | `#[cgp_builder]`      |
| `snapshot_cgp_module!`      | `#[cgp_module]`       |
| `snapshot_cgp_type!`        | `#[cgp_type]`         |
| `snapshot_derive_has_field!`| `#[derive(HasField)]` |
| `snapshot_derive_has_fields!`| `#[derive(HasFields)]` |
| `snapshot_derive_cgp_data!` | `#[derive(CgpData)]`  |
| `snapshot_delegate_components!` | `delegate_components!` |
| `snapshot_check_components!` | `check_components!`   |
| `snapshot_delegate_and_check_components!` | `delegate_and_check_components!` |
| `snapshot_cgp_namespace!`   | `cgp_namespace!`      |
| `snapshot_blanket_trait!`   | `#[blanket_trait]`    |
| `snapshot_derive_build_field!` | `#[derive(BuildField)]` |
| `snapshot_derive_extract_field!` | `#[derive(ExtractField)]` |
| `snapshot_derive_from_variant!` | `#[derive(FromVariant)]` |
| `snapshot_cgp_computer!`    | `#[cgp_computer]`     |
| `snapshot_cgp_producer!`    | `#[cgp_producer]`     |
| `snapshot_cgp_auto_dispatch!` | `#[cgp_auto_dispatch]` |

Each accepts the same argument forms as the macro it wraps, because it drives the production entry
function; `snapshot_cgp_component!` takes both `#[cgp_component(Greeter)]` and the brace form, for
instance.

## Anatomy of an invocation

Every snapshot macro takes the item under test, written exactly as you would write the underlying
macro invocation, followed by a test block naming the generated `#[test]` and the identifier bound
to the pretty-printed expansion:

```rust
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_getter;
use insta::assert_snapshot;

snapshot_cgp_getter! {
    #[cgp_getter]
    pub trait HasName {
        fn name(&self) -> &str;
    }

    expand_has_name(output) {
        assert_snapshot!(output, @"...generated code...")
    }
}
```

That emits the real `#[cgp_getter]` expansion, which is the consumer trait and its blanket impl, the
provider trait, the marker struct, and the `UseField`, `UseFields`, and `RedirectLookup` provider
impls, and then a `fn expand_has_name()` holding the same code as a string. The test-function name
must be unique within its module, so give each snapshot in a file a distinct one.

## Pinning part of an expansion

Some expansions hold far more than the part a test cares about. A `#[derive_dispatch]` component,
for example, expands to the whole component as well as its dispatch items, and the component's own
items already have snapshots of their own. A view limits such a snapshot to the part under test:
add `only: [...]` after the binding, with the name prefixes to keep.

```rust
snapshot_cgp_component! {
    #[cgp_component(AreaCalculator)]
    #[derive_dispatch]
    pub trait HasArea {
        fn area(#[dispatch] &self) -> f64;
    }

    expand_area_calculator(output, only: ["__AreaCalculator__", "UseDispatch"]) {
        insta::assert_snapshot!(output, @"...the walk and the UseDispatch impls...")
    }
}
```

The snapshot then holds each item whose name starts with one of the prefixes, and each impl whose
trait or self type does, in the order the macro emits them. Here that is the hidden walk trait with
its impls, and the `UseDispatch` impl with its `IsProviderFor` impl. The macro still emits the whole
expansion into the module, so the view changes only what the test compares.

## Workflow with `insta`

Write the test with an **empty** inline snapshot first (`assert_snapshot!(output, @"")`), then let
`insta` fill it in:

```bash
cargo insta test -p cgp-tests --test getter   # then: cargo insta review
cargo insta test -p cgp-tests --accept        # accept everything non-interactively
INSTA_UPDATE=always cargo test -p cgp-tests   # or via the env var
```

After the first accept, the inline `@"..."` holds the pretty-printed generated code. On later runs
the test fails if that code changes, showing a diff to re-accept once you have confirmed the change
is intended.

## Notes and limitations

- Pretty-printing goes through [`prettyplease`](https://crates.io/crates/prettyplease),
  with macro-prelude noise stripped first (`cgp_macro_core::functions::strip_macro_prelude`),
  so a snapshot is stable, readable Rust source.
- A derive member re-emits the annotated item itself, since a derive macro produces
  only the code it adds and not the struct or enum it decorates.
