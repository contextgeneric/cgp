/// How an implicit argument uses the context.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContextRead {
    /// It reads from an argument.
    None,
    /// It borrows the context.
    Shared,
    /// It borrows the context mutably.
    Mutable,
}

/// Why a function's reads from the context are not allowed together.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContextReadError {
    /// An argument reads from the context of a function without a receiver.
    NoReceiver,
    /// A mutable read stands beside another read from the context.
    MutableNotAlone,
}

impl ContextReadError {
    /// Whether an argument that uses the context as `read` is at fault for this error.
    pub fn concerns(self, read: ContextRead) -> bool {
        match self {
            ContextReadError::NoReceiver => read != ContextRead::None,
            ContextReadError::MutableNotAlone => read == ContextRead::Mutable,
        }
    }

    /// The user-facing message for this error, spanned on the first argument at fault.
    pub fn message(self) -> &'static str {
        match self {
            ContextReadError::NoReceiver => {
                "an implicit argument without a source reads its field from `self`, which this \
                 function does not take; add `self`, or read from an earlier argument, as \
                 `#[implicit(in foo)]`"
            }
            ContextReadError::MutableNotAlone => {
                "a `&mut` implicit argument must be the only one that reads from `self`, since its \
                 mutable borrow of the context conflicts with reading any other field"
            }
        }
    }
}

/// Checks a function's reads from the context, one for each implicit argument.
///
/// A mutable read borrows the whole context while the argument is in use, so a second borrow would
/// conflict with it. An owned read counts as shared here, although it holds no borrow once it is
/// done. Shared reads combine freely.
///
/// Postcondition: `NoReceiver` exactly when `has_receiver` is false and some read is not `None`;
/// otherwise `MutableNotAlone` exactly when a read is `Mutable` and another one is not `None`.
pub fn check_context_reads(
    has_receiver: bool,
    reads: &[ContextRead],
) -> Result<(), ContextReadError> {
    let count = reads
        .iter()
        .filter(|read| **read != ContextRead::None)
        .count();

    if count > 0 && !has_receiver {
        Err(ContextReadError::NoReceiver)
    } else if count > 1 && reads.contains(&ContextRead::Mutable) {
        Err(ContextReadError::MutableNotAlone)
    } else {
        Ok(())
    }
}
