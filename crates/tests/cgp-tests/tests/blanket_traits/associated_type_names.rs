//! `#[blanket_trait]` on traits whose associated types share a name with something that a bound
//! or the macro itself uses: the trait of the bound, a struct, another associated type, and the
//! context. Each bound means the same in the generated impl as in the trait.
//!
//! See cgp-knowledge-base/cgp/reference/macros/blanket_trait.md.

use core::error::Error;
use core::fmt::{Display, Formatter};

use cgp::core::macros::blanket_trait;

pub trait HasCauseType {
    type Cause;

    fn cause(&self) -> Self::Cause;
}

#[blanket_trait]
pub trait HasError: HasCauseType<Cause = Self::Error> {
    type Error: Error;

    fn describe(&self) -> String {
        let error: Self::Error = self.cause();
        error.to_string()
    }
}

#[derive(Debug, PartialEq)]
pub struct Code(pub u32);

impl From<u8> for Code {
    fn from(value: u8) -> Self {
        Self(value.into())
    }
}

pub trait HasCodeTypes {
    type Raw;
    type Origin;

    fn raw(&self) -> Self::Raw;

    fn origin(&self) -> Self::Origin;
}

#[blanket_trait]
pub trait HasCode: HasCodeTypes<Raw = Self::Code, Origin = Self::Context> {
    type Code: Into<Code> + Into<Self::Context>;

    type Context: PartialEq;

    fn code(&self) -> Code {
        self.raw().into()
    }

    fn is_own_code(&self) -> bool {
        let context: Self::Context = self.raw().into();
        context == self.origin()
    }
}

#[derive(Debug)]
pub struct Timeout;

impl Display for Timeout {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        write!(f, "timed out")
    }
}

impl Error for Timeout {}

pub struct App {
    pub code: u8,
    pub origin: u64,
}

impl HasCauseType for App {
    type Cause = Timeout;

    fn cause(&self) -> Timeout {
        Timeout
    }
}

impl HasCodeTypes for App {
    type Raw = u8;
    type Origin = u64;

    fn raw(&self) -> u8 {
        self.code
    }

    fn origin(&self) -> u64 {
        self.origin
    }
}

const APP: App = App { code: 7, origin: 7 };

// Property: an associated type named like the trait in its bound has the supertrait's type, and
// a default body can use the bound.
#[test]
fn a_type_named_like_its_bound_has_the_type_of_the_supertrait() {
    fn describe<Context: HasError>(context: &Context) -> String {
        context.describe()
    }

    assert_eq!(describe(&APP), "timed out");
}

// Property: a bound names the struct `Code`, and not the associated type of that name, while
// `Self::Context` in a bound is the other associated type.
// Concern: a type called `Context` could take the name of the macro's own context parameter.
// Handled: the name of a type's parameter ends in `Type__`.
#[test]
fn bounds_tell_types_of_equal_names_apart() {
    fn code<Context: HasCode>(context: &Context) -> (Code, bool) {
        (context.code(), context.is_own_code())
    }

    assert_eq!(code(&APP), (Code(7), true));
    assert_eq!(code(&App { origin: 8, ..APP }), (Code(7), false));
}
