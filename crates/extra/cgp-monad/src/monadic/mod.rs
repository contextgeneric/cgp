/// The monad that continues on `Ok`, as `Result::and_then` does.
pub mod and_then;
/// The identity monad.
pub mod ident;
/// The monad that continues on `Err`, as `Result::or_else` does.
pub mod or_else;
