//! `#[handle_error]` on a `#[cgp_impl]` provider rewrites the magic methods of every method, under
//! a `&self`, a `&mut self`, or without a receiver, with the provider's context type in place of
//! `Self`, in each form of the impl header and in the `#[cgp_impl(Self)]` form.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/handle_error.md, and
//! cgp-knowledge-base/cgp/reference/attributes/handle_error.md for the user-facing rules.

use core::marker::PhantomData;
use core::num::ParseIntError;

use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContext, ErrorRaiserWithContextComponent,
    ErrorTypeProviderComponent, ErrorWrapper, ErrorWrapperComponent, ErrorWrapperWithContext,
    ErrorWrapperWithContextComponent,
};
use cgp::core::field::traits::HasField;
use cgp::prelude::*;

#[cgp_component(LevelLoader)]
#[use_type(HasErrorType.Error)]
pub trait CanLoadLevel {
    fn load_level(&self, text: &str) -> Result<u32, Error>;

    fn bump_level(&mut self, text: &str) -> Result<u32, Error>;

    fn parse_level(text: &str) -> Result<u32, Error>;
}

/// A trait a context implements directly, through `#[cgp_impl(Self)]`.
pub trait CanCheckName: HasErrorType {
    fn check_name(&self) -> Result<(), Self::Error>;
}

#[derive(HasField)]
pub struct App {
    pub name: String,
    pub max_level: u32,
}

#[derive(HasField)]
pub struct PinnedApp {
    pub name: String,
}

#[cgp_impl(new FormatMessage)]
impl<'a, Context> ErrorRaiser<FormattedArguments<'a>> for Context
where
    Context: HasErrorType<Error = String>,
{
    fn raise_error(message: FormattedArguments<'a>) -> String {
        message.arguments.to_string()
    }
}

#[cgp_impl(FormatMessage)]
impl<Context> ErrorRaiser<ParseIntError> for Context
where
    Context: HasErrorType<Error = String>,
{
    fn raise_error(error: ParseIntError) -> String {
        format!("not a number: {error}")
    }
}

#[cgp_impl(new FormatWrap)]
impl<'a, Context> ErrorWrapper<FormattedArguments<'a>> for Context
where
    Context: HasErrorType<Error = String>,
{
    fn wrap_error(error: String, detail: FormattedArguments<'a>) -> String {
        format!("{}: {error}", detail.arguments)
    }
}

/// Raises through the context's plain raiser, then prefixes the context's name, so a test sees
/// that a call with a receiver reached the context.
#[cgp_impl(new RaiseWithName)]
impl<Context, Source> ErrorRaiserWithContext<Source> for Context
where
    Context: CanRaiseError<Source>
        + HasErrorType<Error = String>
        + HasField<Symbol!("name"), Value = String>,
{
    fn raise_error_with_context(&self, source: Source) -> String {
        format!(
            "[{}] {}",
            self.get_field(PhantomData),
            <Context as CanRaiseError<Source>>::raise_error(source)
        )
    }
}

/// Wraps through the context's plain wrapper, then prefixes the context's name.
#[cgp_impl(new WrapWithName)]
impl<Context, Detail> ErrorWrapperWithContext<Detail> for Context
where
    Context: CanWrapError<Detail>
        + HasErrorType<Error = String>
        + HasField<Symbol!("name"), Value = String>,
{
    fn wrap_error_with_context(&self, error: String, detail: Detail) -> String {
        format!(
            "[{}] {}",
            self.get_field(PhantomData),
            <Context as CanWrapError<Detail>>::wrap_error(error, detail)
        )
    }
}

// The bare header, which lets the macro insert `__Context__`, with a `&self`, a `&mut self`, and no
// receiver, and an implicit argument.
#[cgp_impl(new LoadCheckedLevel)]
#[handle_error]
impl LevelLoader {
    fn load_level(&self, text: &str, #[implicit] max_level: u32) -> Result<u32, Error> {
        let level = text
            .parse::<u32>()
            .raise_and_wrap_error::<ParseIntError>("loading {text}")?;
        if level > max_level {
            return Err(raise_error!("level {level} is above {max_level}"));
        }
        Ok(level)
    }

    fn bump_level(&mut self, text: &str) -> Result<u32, Error> {
        let level = text
            .parse::<u32>()
            .raise_and_wrap_error::<ParseIntError>("bumping by {text}")?;
        Ok(level + 1)
    }

    fn parse_level(text: &str) -> Result<u32, Error> {
        text.parse::<u32>()
            .raise_and_wrap_error::<ParseIntError>("parsing {text}")
    }
}

// The header with `for Context`, a listed source type, and the error type pinned by the provider's
// own import.
#[cgp_impl(new LoadPinnedLevel)]
#[handle_error(ParseIntError)]
#[use_type(HasErrorType.{Error = String})]
impl<Context> LevelLoader for Context {
    fn load_level(&self, text: &str) -> Result<u32, Error> {
        text.parse::<u32>().raise_error()
    }

    fn bump_level(&mut self, text: &str) -> Result<u32, Error> {
        let level: u32 = text.parse().raise_error()?;
        if level == u32::MAX {
            return Err(raise_error!("level {level} cannot grow"));
        }
        Ok(level + 1)
    }

    fn parse_level(text: &str) -> Result<u32, Error> {
        Err(raise_error!("no context to parse {text}"))
    }
}

#[cgp_impl(Self)]
#[handle_error]
impl CanCheckName for App {
    fn check_name(&self) -> Result<(), Error> {
        if self.name.is_empty() {
            return Err(raise_error!("the name is empty"));
        }
        Ok(())
    }
}

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: FormatMessage,
        ErrorWrapperComponent: FormatWrap,
        ErrorRaiserWithContextComponent: RaiseWithName,
        ErrorWrapperWithContextComponent: WrapWithName,
        LevelLoaderComponent: LoadCheckedLevel,
    }
}

delegate_components! {
    PinnedApp {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: FormatMessage,
        ErrorWrapperComponent: FormatWrap,
        ErrorRaiserWithContextComponent: RaiseWithName,
        ErrorWrapperWithContextComponent: WrapWithName,
        LevelLoaderComponent: LoadPinnedLevel,
    }
}

check_components! {
    App {
        LevelLoaderComponent,
    }
    PinnedApp {
        LevelLoaderComponent,
    }
}

// Property: in `#[cgp_impl]`, for all methods of a provider with the bare header, each magic
// method gives the result of its expansion written by hand with `__Context__` in place of `Self`:
// with a receiver, every raise and wrap goes through the context, and without one none does.
// Relies on: the desugaring's unit tests under `QualifiedSelf::Type`, and the providers above.
// Reaches: `"x"` fails to parse, so each magic method's `Err` arm runs; `"7"` parses but is above
// the limit of 5, so `raise_error!` runs.
#[test]
fn bare_header_provider_raises_and_wraps_in_every_method() {
    let mut app = App {
        name: "app".to_owned(),
        max_level: 5,
    };

    assert_eq!(app.load_level("3"), Ok(3));
    assert_eq!(
        app.load_level("x"),
        Err("[app] loading x: [app] not a number: invalid digit found in string".to_owned()),
    );
    assert_eq!(
        app.load_level("7"),
        Err("[app] level 7 is above 5".to_owned())
    );
    assert_eq!(app.bump_level("3"), Ok(4));
    assert_eq!(
        app.bump_level("x"),
        Err("[app] bumping by x: [app] not a number: invalid digit found in string".to_owned()),
        "a call under `&mut self` borrows the context",
    );
    assert_eq!(
        <App as CanLoadLevel>::parse_level("x"),
        Err("parsing x: not a number: invalid digit found in string".to_owned()),
    );
}

// Property: in `#[cgp_impl]`, for all methods of a provider whose header names its context with
// `for Context`, the magic methods raise through that context, an untyped `.raise_error()` through
// the attribute's listed source type, beside the provider's own pinned error import. The listed
// type gives `CanRaiseErrorWithContext<ParseIntError>` to the methods with a receiver and
// `CanRaiseError<ParseIntError>` to `parse_level`, which has none.
// Relies on: `add_error_import`'s postcondition, which keeps the pinned import.
// Reaches: `"x"` fails to parse, so `.raise_error()` runs its `Err` arm; `u32::MAX` parses, so
// `raise_error!` runs.
#[test]
fn for_context_provider_raises_with_a_pinned_import() {
    let mut app = PinnedApp {
        name: "pinned".to_owned(),
    };

    assert_eq!(
        app.load_level("x"),
        Err("[pinned] not a number: invalid digit found in string".to_owned()),
    );
    let max = u32::MAX.to_string();
    assert_eq!(
        app.bump_level(&max),
        Err(format!("[pinned] level {max} cannot grow")),
    );
    assert_eq!(
        <PinnedApp as CanLoadLevel>::parse_level("7"),
        Err("no context to parse 7".to_owned())
    );
}

// Property: for `#[cgp_impl(Self)]`, the passthrough keeps `Self` as the context, and a magic
// method raises through the context's own wiring.
// Relies on: `qualified_self`'s postcondition for the passthrough, and `App`'s raiser.
// Reaches: an empty name takes the `raise_error!` branch.
#[test]
fn self_impl_raises_through_the_context() {
    let app = App {
        name: String::new(),
        max_level: 5,
    };

    assert_eq!(app.check_name(), Err("[] the name is empty".to_owned()));
}
