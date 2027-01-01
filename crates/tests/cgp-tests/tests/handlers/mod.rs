//! One unit test per file. Each file is self-contained: it defines its own
//! providers, context types, and wiring at module scope so that the type-level
//! setup of one test never leaks into another.

// The `#[cgp_computer]` / `#[cgp_producer]` macros and the `Handler` family:
// runtime tests that a single function definition yields a provider usable
// across the whole computation family (compute / try_compute / produce / handle
// and their async and by-ref variants).
pub mod computer_macro;
pub mod computer_macro_arity;
pub mod computer_macro_generics;
pub mod computer_macro_named;
pub mod computer_macro_output;
pub mod computer_macro_visibility;
pub mod handler_macro;
pub mod macros_without_prelude;
pub mod producer_macro;
pub mod producer_macro_output;
pub mod raw_function_names;

// The `PipeHandlers` combinator: chaining computers, and chaining handlers with
// the `Promote*` adapters that lift a simpler handler into a more capable one.
pub mod pipe_computers;
pub mod pipe_handlers;

// Each step of promotion, each entry of the bundles, and the handlers without a computation of
// their own, over providers written by hand.
pub mod leaf_handlers;
pub mod promotion_bundles;
pub mod promotion_steps;

// A borrowed input without a known size, such as `str`: the steps, and the wiring by input.
pub mod unsized_input_wiring;
pub mod unsized_inputs;
