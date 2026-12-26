//! Reads from an argument beside a mutable read from the context, under a `self` that is taken by
//! value, in an `async` method, and in a function that starts a build.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp::core::field::traits::FinalizeBuild;
use cgp::prelude::*;
use futures::executor::block_on;

#[derive(HasField)]
pub struct Message {
    pub text: String,
}

#[derive(HasField)]
pub struct Buffer {
    pub lines: Vec<String>,
    pub limit: usize,
}

#[derive(HasField)]
pub struct Logger {
    pub buffer: Buffer,
    pub text: String,
    pub limit: usize,
}

fn logger(limit: usize) -> Logger {
    Logger {
        buffer: Buffer {
            lines: Vec::new(),
            limit,
        },
        text: "logger".to_owned(),
        limit: 0,
    }
}

#[cgp_fn]
pub fn append(
    &mut self,
    message: &Message,
    #[implicit] buffer: &mut Buffer,
    #[implicit(in message)] text: &str,
    #[implicit(in buffer)] limit: usize,
) {
    if buffer.lines.len() < limit {
        buffer.lines.push(text.to_owned());
    }
}

// Concern: a mutable read must be the only read from the context, and here two more arguments
//   stand beside it.
// Handled: check_context_reads counts the reads from the context alone. The other two borrow the
//   message, and the mutable argument itself, which the body can change once `limit` is copied.
// Reaches: the context has a `text` and a `limit` with other values.
#[test]
fn a_mutable_read_stands_beside_reads_from_arguments() {
    let mut logger = logger(1);

    for text in ["first", "second"] {
        logger.append(&Message {
            text: text.to_owned(),
        });
    }

    assert_eq!(logger.buffer.lines, ["first"]);
}

#[cgp_fn]
pub fn into_line(self, message: &Message, #[implicit(in message)] text: &str) -> String {
    text.to_owned()
}

// Concern: a function that takes `self` by value cannot read an implicit argument from the context.
// Handled: a read from an argument does not use `self`.
// Reaches: the context has a `text` with another value.
#[test]
fn a_consumed_context_stands_beside_a_read_from_an_argument() {
    let message = Message {
        text: "hello".to_owned(),
    };

    assert_eq!(logger(0).into_line(&message), "hello");
}

#[cgp_component(Sender)]
#[async_trait]
pub trait CanSend<Request> {
    async fn send(&self, request: Request) -> usize;
}

#[cgp_impl(new SendText)]
impl<Request> Sender<Request> {
    async fn send(&self, request: Request, #[implicit(in request)] text: &str) -> usize {
        core::future::ready(()).await;
        text.len()
    }
}

delegate_components! {
    Logger {
        SenderComponent: SendText,
    }
}

// Concern: an `async` method moves its arguments into the future, and `text` borrows one of them.
// Handled: the binding stands inside the body, after the move.
// Reaches: the context has a `text` with another length.
#[test]
fn an_async_method_borrows_from_an_argument_that_it_owns() {
    let logger = logger(0);
    let sent = logger.send(Message {
        text: "hello, world".to_owned(),
    });

    assert_eq!(block_on(sent), 12);
}

#[derive(HasField)]
pub struct Options {
    pub size: u32,
}

#[derive(Debug, PartialEq, CgpData)]
pub struct Cache {
    pub capacity: u32,
}

#[cgp_fn]
#[builder(capacity => init_capacity)]
pub fn capacity_of<Args>(options: &Args, #[implicit(in options)] size: u32) -> u32 {
    size * 2
}

// Concern: a builder step calls the function that it annotates, whose implicit argument has left
//   the signature.
// Handled: the step passes the regular argument, and the function reads its field.
#[test]
fn a_function_that_starts_a_build_reads_from_its_argument() {
    let cache = Cache::init_capacity(&Options { size: 8 }).finalize_build();

    assert_eq!(cache, Cache { capacity: 16 });
}
