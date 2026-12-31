//! `#[derive_dispatch]` on components that allow a type without a known size, such as `str`: as
//! the dispatched parameter, as another parameter, as an associated type, and as an imported type.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/dispatch.md and
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use core::fmt::Debug;

use cgp::core::component::UseDispatch;
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::prelude::*;

#[derive(Debug, PartialEq)]
pub struct Word(pub String);

#[derive(Debug, PartialEq)]
pub struct Count(pub usize);

#[derive(Debug, PartialEq, CgpData)]
pub enum Token {
    Word(Word),
    Count(Count),
}

pub struct App;

#[cgp_component(Describer)]
#[derive_dispatch]
pub trait CanDescribe<T: ?Sized + Debug> {
    fn describe(&self, #[dispatch] value: &T) -> String;
}

#[cgp_impl(new DescribeDebug)]
impl<T: ?Sized + Debug> Describer<T> {
    fn describe(&self, value: &T) -> String {
        format!("{value:?}")
    }
}

#[cgp_component(Matcher)]
#[derive_dispatch]
pub trait CanMatch<T, Pattern>
where
    Pattern: ?Sized + PartialEq<T>,
{
    fn matches(&self, #[dispatch] value: &T, pattern: &Pattern) -> bool;
}

#[cgp_impl(new MatchEqual)]
impl<T, Pattern> Matcher<T, Pattern>
where
    Pattern: ?Sized + PartialEq<T>,
{
    fn matches(&self, value: &T, pattern: &Pattern) -> bool {
        pattern == value
    }
}

impl PartialEq<Word> for str {
    fn eq(&self, other: &Word) -> bool {
        self == other.0
    }
}

impl PartialEq<Count> for str {
    fn eq(&self, other: &Count) -> bool {
        self.len() == other.0
    }
}

impl PartialEq<Token> for str {
    fn eq(&self, _: &Token) -> bool {
        unreachable!("the walk compares with a payload")
    }
}

#[cgp_component(Viewer)]
#[derive_dispatch]
pub trait CanView<T> {
    type View: ?Sized + Debug;

    fn view<'a>(&self, #[dispatch] value: &'a T) -> &'a Self::View;
}

#[cgp_impl(new ViewWord)]
impl Viewer<Word> {
    type View = str;

    fn view<'a>(&self, value: &'a Word) -> &'a str {
        &value.0
    }
}

#[cgp_impl(new ViewCount)]
impl Viewer<Count> {
    type View = str;

    fn view<'a>(&self, _value: &'a Count) -> &'a str {
        "count"
    }
}

delegate_components! {
    App {
        open {DescriberComponent, MatcherComponent, ViewerComponent};

        @DescriberComponent.[str, Word, Count]: DescribeDebug,
        @DescriberComponent.Token: UseDispatch,

        @MatcherComponent.[Word, Count].str: MatchEqual,
        @MatcherComponent.Token.str: UseDispatch,

        @ViewerComponent.Word: ViewWord,
        @ViewerComponent.Count: ViewCount,
        @ViewerComponent.Token: UseDispatch,
    }
}

// Property: for all variants `V(p)` of `Token`, `App.describe(&Token::V(p))` equals
//   `App.describe(&p)`, for a component whose dispatched parameter also takes `str`.
#[test]
fn dispatches_a_parameter_that_may_be_unsized() {
    assert_eq!(App.describe("text"), "\"text\"");
    assert_eq!(
        App.describe(&Token::Word(Word("a".to_owned()))),
        "Word(\"a\")"
    );
    assert_eq!(App.describe(&Token::Count(Count(3))), "Count(3)");
}

// Property: for all variants `V(p)` of `Token` and all `s: str`,
//   `App.matches(&Token::V(p), s)` equals `App.matches(&p, s)`.
// Concern: the bound on `Pattern` both allows `str` and names the dispatched type, so the walk
//   needs one half for each step's payload and the other for every item.
// Handled: the walk takes `Pattern: ?Sized` with the bounds that name no dispatched type.
#[test]
fn passes_an_unsized_parameter_whose_bound_names_the_dispatched_one() {
    let word = Token::Word(Word("abc".to_owned()));
    assert!(App.matches(&word, "abc"));
    assert!(!App.matches(&word, "abd"));
    assert!(App.matches(&Token::Count(Count(3)), "abd"));
}

// Property: for all variants `V(p)` of `Token`, `App.view(&Token::V(p))` equals `App.view(&p)`,
//   where the shared associated type is `str`.
#[test]
fn shares_an_unsized_associated_type() {
    assert_eq!(App.view(&Token::Word(Word("abc".to_owned()))), "abc");
    assert_eq!(App.view(&Token::Count(Count(3))), "count");
}

pub trait HasNameType {
    type Name: ?Sized;
}

#[cgp_component(NameReader)]
#[derive_dispatch]
#[use_type(HasNameType.Name, HasErrorType.Error)]
pub trait CanReadName {
    fn read_name(#[dispatch] &self) -> Result<&Name, Error>;

    fn is_named(#[dispatch] &self, name: &Name) -> bool;
}

impl HasNameType for Word {
    type Name = str;
}

impl HasNameType for Count {
    type Name = str;
}

impl HasNameType for Token {
    type Name = str;
}

delegate_components! {
    Word {
        ErrorTypeProviderComponent: UseType<String>,
    }
}

delegate_components! {
    Count {
        ErrorTypeProviderComponent: UseType<String>,
    }
}

impl CanReadName for Word {
    fn read_name(&self) -> Result<&str, String> {
        Ok(&self.0)
    }

    fn is_named(&self, name: &str) -> bool {
        self.0 == name
    }
}

impl CanReadName for Count {
    fn read_name(&self) -> Result<&str, String> {
        Err("a count has no name".to_owned())
    }

    fn is_named(&self, _name: &str) -> bool {
        false
    }
}

delegate_components! {
    Token {
        ErrorTypeProviderComponent: UseType<String>,
        NameReaderComponent: UseDispatch,
    }
}

// Property: for all variants `V(p)` of `Token`, a method on `Token::V(p)` equals the method on
//   `p`, where the import `Name` is `str`.
// Concern: the macro cannot see that `Name` may be unsized, and `Result<_, Error>` needs a
//   sized `Error`, so neither answer fits both imports.
// Handled: an import takes `?Sized` when the methods name it only behind a reference.
#[test]
fn shares_an_unsized_import_beside_a_sized_one() {
    let word = Token::Word(Word("abc".to_owned()));
    let count = Token::Count(Count(3));

    assert_eq!(word.read_name(), Ok("abc"));
    assert_eq!(count.read_name(), Err("a count has no name".to_owned()));
    assert!(word.is_named("abc"));
    assert!(!count.is_named("abc"));
}
