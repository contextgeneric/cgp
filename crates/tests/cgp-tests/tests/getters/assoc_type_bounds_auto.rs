//! `#[cgp_auto_getter]` on a getter trait whose associated type has a bound that names something
//! else: a trait with the name of the type, a supertrait's type through `Self`, a type that
//! `#[use_type]` imports, and a struct with the name of the type. Each bound means the same in the
//! blanket impl as in the trait.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_auto_getter.md.

use core::error::Error;
use core::fmt::{Display, Formatter};

use cgp::core::error::ErrorTypeProviderComponent;
use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasFailure {
    type Error: Error;

    fn failure(&self) -> &Self::Error;
}

#[cgp_auto_getter]
pub trait HasReason: HasErrorType {
    type Reason: Clone + Into<Self::Error>;

    fn reason(&self) -> &Self::Reason;
}

#[cgp_auto_getter]
#[use_type(HasErrorType.Error)]
pub trait HasHint {
    type Hint: Clone + Into<Error>;

    fn hint(&self) -> &Self::Hint;
}

#[derive(Debug, PartialEq)]
pub struct Code(pub u32);

impl From<u8> for Code {
    fn from(value: u8) -> Self {
        Self(value.into())
    }
}

#[cgp_auto_getter]
pub trait HasCode {
    type Code: Clone + Into<Code>;

    fn code(&self) -> &Self::Code;
}

#[derive(Debug)]
pub struct Timeout;

impl Display for Timeout {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        write!(f, "timed out")
    }
}

impl Error for Timeout {}

#[derive(HasField)]
pub struct App {
    pub failure: Timeout,
    pub reason: &'static str,
    pub hint: &'static str,
    pub code: u8,
}

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
    }
}

type ErrorOf<Context> = <Context as HasErrorType>::Error;

/// Reads every getter through its trait alone, and uses the bound of each type.
fn summary<Context>(context: &Context) -> (String, ErrorOf<Context>, ErrorOf<Context>, Code)
where
    Context: HasErrorType + HasFailure + HasReason + HasHint + HasCode,
{
    (
        context.failure().to_string(),
        context.reason().clone().into(),
        context.hint().clone().into(),
        context.code().clone().into(),
    )
}

// Property: for every bound above, the getter returns the field of its name.
#[test]
fn auto_getter_reads_types_with_bounds_on_other_names() {
    let app = App {
        failure: Timeout,
        reason: "no answer",
        hint: "try again",
        code: 7,
    };

    assert_eq!(
        summary(&app),
        (
            "timed out".to_owned(),
            "no answer".to_owned(),
            "try again".to_owned(),
            Code(7),
        )
    );
}
