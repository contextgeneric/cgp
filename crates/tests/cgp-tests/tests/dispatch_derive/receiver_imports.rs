//! Receiver dispatch on traits whose `#[use_type]` imports rename a type or import two types that
//! share an associated type's name, each of which every payload must share with the enum.

use cgp::core::component::UseDispatch;
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::prelude::*;

#[cgp_type(NoteTypeProvider)]
pub trait HasNoteType {
    type Error;
}

#[cgp_component(Checker)]
#[derive_dispatch]
#[use_type(HasErrorType.{Error as Failure})]
pub trait CanCheck {
    fn check(#[dispatch] &self) -> Result<u32, Failure>;
}

#[cgp_component(Annotator)]
#[derive_dispatch]
#[use_type(HasErrorType.Error, HasNoteType.{Error as Note})]
pub trait CanAnnotate {
    fn annotate(#[dispatch] &self) -> Result<Note, Error>;
}

#[derive(Debug)]
pub struct Good(pub u32);
#[derive(Debug)]
pub struct Bad;

impl CanCheck for Good {
    fn check(&self) -> Result<u32, String> {
        Ok(self.0)
    }
}

impl CanCheck for Bad {
    fn check(&self) -> Result<u32, String> {
        Err("bad".to_owned())
    }
}

impl CanAnnotate for Good {
    fn annotate(&self) -> Result<u8, String> {
        Ok(self.0 as u8)
    }
}

impl CanAnnotate for Bad {
    fn annotate(&self) -> Result<u8, String> {
        Err("bad".to_owned())
    }
}

delegate_components! {
    Good {
        ErrorTypeProviderComponent: UseType<String>,
        NoteTypeProviderComponent: UseType<u8>,
    }
}

delegate_components! {
    Bad {
        ErrorTypeProviderComponent: UseType<String>,
        NoteTypeProviderComponent: UseType<u8>,
    }
}

#[derive(Debug, CgpData)]
pub enum Reading {
    Good(Good),
    Bad(Bad),
}

delegate_components! {
    Reading {
        ErrorTypeProviderComponent: UseType<String>,
        NoteTypeProviderComponent: UseType<u8>,
        [CheckerComponent, AnnotatorComponent]: UseDispatch,
    }
}

check_components! {
    Reading {
        CheckerComponent,
        AnnotatorComponent,
    }
}

// Concern: an import renamed with `as` is written `Failure` in the trait, while the provider trait
//   projects it as `<__Context__ as HasErrorType>::Error`, so a walk that matched the written
//   name would miss the projection and keep the context in its signature.
// Handled: the walk matches each projection by the associated type's own name, `Error`.
// Property: for all variants `V(p)` of `Reading`, `Reading::V(p).check()` equals `p.check()`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Good` returns `Ok` and `Bad` the shared `Failure`, so both payloads' types pass
//   through the enum's.
#[test]
fn a_renamed_import_is_shared_by_every_payload() {
    assert_eq!(Reading::Good(Good(3)).check(), Good(3).check());
    assert_eq!(Reading::Bad(Bad).check(), Err("bad".to_owned()));
}

// Concern: two imports whose associated types share the name `Error` could take one walk
//   parameter name, `__Error__`, twice.
// Handled: the second projection takes a numbered parameter, so each import keeps its own.
// Property: for all variants `V(p)` of `Reading`, `Reading::V(p).annotate()` equals
//   `p.annotate()`, with `Note` and `Error` each the payload's own type.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Good` returns a `Note` and `Bad` an `Error`, so both imports reach the result.
#[test]
fn two_imports_with_one_associated_name_stay_apart() {
    assert_eq!(Reading::Good(Good(7)).annotate(), Good(7).annotate());
    assert_eq!(Reading::Bad(Bad).annotate(), Err("bad".to_owned()));
}
