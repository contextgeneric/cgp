//! Entrypoint for the `logging` concept: the logging components of `cgp-log` and `cgp-log-extra`,
//! and `#[handle_log]`. Each module checks one part:
//!
//! - `magic_macros`: `#[cgp_fn]` functions log through a context's wiring; a level whose filter is
//!   wired to `IgnoreLog` skips its calls before they evaluate their fields; a recorded call carries
//!   its site, message, and typed fields after the context's common fields. It also covers
//!   `log_any_level!`, a function without a receiver, `.await` and `?` in a field, and a field that
//!   mutates a `&mut self` context.
//! - `provider_methods`: a `#[cgp_impl]` provider's methods log with and without a receiver.
//! - `call_site_shared_by_contexts`: one call site run on two contexts passes each call its own
//!   context through `CanLogWithContext`.
//! - `log_without_context`: `LogWithoutContext` serves a call with a receiver through the context's
//!   `CanLog`.
//! - `raised_errors`: a higher-order raiser logs each error its inner raiser raises, through `CanLog`
//!   without a context and through `CanLogWithContext` into the context with one.
//! - `every_level_array_key`: the array-key form wires `CanFilterLog`, `CanLog`, and
//!   `CanLogWithContext` for every level at once.
//! - `namespace_paths` and `namespace_wiring`: a context that joins `DefaultNamespace` wires the
//!   components by their paths.
//! - `expand_handle_log` and `expand_handle_log_impl`: the attribute's expansions, pinned as
//!   snapshots.
//! - `recording`: the recording logger the other modules wire.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_log.md and
//! cgp-knowledge-base/cgp/reference/components/can_log.md.

pub mod logging;
