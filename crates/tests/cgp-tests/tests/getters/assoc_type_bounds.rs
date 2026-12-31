//! `#[cgp_getter]` on a getter trait whose associated type has a bound that names something else:
//! a trait with the name of the type, a supertrait's type through `Self`, a type that
//! `#[use_type]` imports, and a struct with the name of the type. Each bound means the same in the
//! generated impls as in the trait, whichever provider reads the field.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_getter.md.

use core::error::Error;
use core::fmt::{Display, Formatter};

use cgp::core::component::{UseFields, WithProvider};
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::core::field::impls::UseField;
use cgp::prelude::*;

#[cgp_getter]
pub trait HasFailure {
    type Error: Error;

    fn failure(&self) -> &Self::Error;
}

#[cgp_getter]
pub trait HasReason: HasErrorType {
    type Reason: Clone + Into<Self::Error>;

    fn reason(&self) -> &Self::Reason;
}

#[cgp_getter]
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

#[cgp_getter]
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

fn expected() -> (String, String, String, Code) {
    (
        "timed out".to_owned(),
        "no answer".to_owned(),
        "try again".to_owned(),
        Code(7),
    )
}

#[derive(HasField)]
pub struct ByMethodName {
    pub failure: Timeout,
    pub reason: &'static str,
    pub hint: &'static str,
    pub code: u8,
}

delegate_components! {
    ByMethodName {
        ErrorTypeProviderComponent: UseType<String>,
        [
            FailureGetterComponent,
            ReasonGetterComponent,
            HintGetterComponent,
            CodeGetterComponent,
        ]:
            UseFields,
    }
}

// Property: for every bound above, a getter wired to `UseFields` returns the field of its name.
#[test]
fn use_fields_reads_types_with_bounds_on_other_names() {
    let context = ByMethodName {
        failure: Timeout,
        reason: "no answer",
        hint: "try again",
        code: 7,
    };

    assert_eq!(summary(&context), expected());
}

#[derive(HasField)]
pub struct ByFieldTag {
    pub last_failure: Timeout,
    pub last_reason: &'static str,
    pub last_hint: &'static str,
    pub last_code: u8,
}

delegate_components! {
    ByFieldTag {
        ErrorTypeProviderComponent: UseType<String>,
        FailureGetterComponent: UseField<Symbol!("last_failure")>,
        ReasonGetterComponent: UseField<Symbol!("last_reason")>,
        HintGetterComponent: UseField<Symbol!("last_hint")>,
        CodeGetterComponent: UseField<Symbol!("last_code")>,
    }
}

// Property: for every bound above, a getter wired to `UseField` returns the field of the tag.
#[test]
fn use_field_reads_types_with_bounds_on_other_names() {
    let context = ByFieldTag {
        last_failure: Timeout,
        last_reason: "no answer",
        last_hint: "try again",
        last_code: 7,
    };

    assert_eq!(summary(&context), expected());
}

#[derive(HasField)]
pub struct ByInnerProvider {
    pub last_failure: Timeout,
    pub last_reason: &'static str,
    pub last_hint: &'static str,
    pub last_code: u8,
}

delegate_components! {
    ByInnerProvider {
        ErrorTypeProviderComponent: UseType<String>,
        FailureGetterComponent: WithProvider<UseField<Symbol!("last_failure")>>,
        ReasonGetterComponent: WithProvider<UseField<Symbol!("last_reason")>>,
        HintGetterComponent: WithProvider<UseField<Symbol!("last_hint")>>,
        CodeGetterComponent: WithProvider<UseField<Symbol!("last_code")>>,
    }
}

// Property: for every bound above, a getter wired to `WithProvider` returns what the inner
// `FieldGetter` reads.
#[test]
fn with_provider_reads_types_with_bounds_on_other_names() {
    let context = ByInnerProvider {
        last_failure: Timeout,
        last_reason: "no answer",
        last_hint: "try again",
        last_code: 7,
    };

    assert_eq!(summary(&context), expected());
}
