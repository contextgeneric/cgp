use cgp_monad::monadic::or_else::OrElseMonadic;
use cgp_monad::providers::PipeMonadic;

/// Dispatches a value through a list of matchers.
pub type DispatchMatchers<Providers> = PipeMonadic<OrElseMonadic, Providers>;
