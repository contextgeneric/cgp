use cgp_monad::monadic::or_else::OrElseMonadic;
use cgp_monad::providers::PipeMonadic;

/// Dispatches a value through a list of matchers.
///
/// See
/// [`MatchWithHandlers`](https://contextgeneric.dev/docs/reference/providers/dispatch/match_with_handlers).
pub type DispatchMatchers<Providers> = PipeMonadic<OrElseMonadic, Providers>;
