//! The test of `check_context_reads`, which holds the rules on a function's reads from the context.

use cgp_macro_core::types::implicits::ContextRead::{self, Mutable, None, Shared};
use cgp_macro_core::types::implicits::ContextReadError::{self, MutableNotAlone, NoReceiver};
use cgp_macro_core::types::implicits::check_context_reads;

type Checked = Result<(), ContextReadError>;

/// Every list of up to two reads, with its result with a receiver and without one.
const EXPECTED: [(&[ContextRead], Checked, Checked); 13] = [
    (&[], Ok(()), Ok(())),
    (&[None], Ok(()), Ok(())),
    (&[Shared], Ok(()), Err(NoReceiver)),
    (&[Mutable], Ok(()), Err(NoReceiver)),
    (&[None, None], Ok(()), Ok(())),
    (&[None, Shared], Ok(()), Err(NoReceiver)),
    (&[None, Mutable], Ok(()), Err(NoReceiver)),
    (&[Shared, None], Ok(()), Err(NoReceiver)),
    (&[Shared, Shared], Ok(()), Err(NoReceiver)),
    (&[Shared, Mutable], Err(MutableNotAlone), Err(NoReceiver)),
    (&[Mutable, None], Ok(()), Err(NoReceiver)),
    (&[Mutable, Shared], Err(MutableNotAlone), Err(NoReceiver)),
    (&[Mutable, Mutable], Err(MutableNotAlone), Err(NoReceiver)),
];

// Property: the postcondition of check_context_reads, for every list of up to two reads, with and
//   without a receiver. The rules concern one read or a pair, so longer lists add no case.
#[test]
fn check_context_reads_follows_the_rules_for_every_pair() {
    for (reads, with_receiver, without_receiver) in EXPECTED {
        assert_eq!(
            check_context_reads(true, reads),
            with_receiver,
            "{reads:?} with a receiver",
        );
        assert_eq!(
            check_context_reads(false, reads),
            without_receiver,
            "{reads:?} without a receiver",
        );
    }
}
