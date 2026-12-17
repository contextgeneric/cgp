//! Builder steps over the source shapes the design's corner cases list: a generic source, a
//! tuple field, a raw field name, an argument written as a pattern, a record-form initializer, a
//! `#[handle_error]` source, and a source whose trait the attribute names.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/builder.md.

use core::num::ParseIntError;

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    RaiseErrorWithoutContext,
};
use cgp::core::field::impls::IsNothing;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder, HasField};
use cgp::core::field::types::Index;
use cgp::extra::error::{DisplayError, RaiseFrom};
use cgp::prelude::*;

#[derive(Debug, PartialEq, CgpData)]
pub struct Pair(pub u32, pub String);

#[cgp_fn]
#[builder(0 => build_first)]
pub fn first_value(&self) -> u32 {
    7
}

#[cgp_fn]
#[builder(1 => build_second)]
pub fn second_value(&self) -> String
where
    Self: HasField<Index<0>, Value = u32>,
{
    format!(
        "after {}",
        self.get_field(core::marker::PhantomData::<Index<0>>)
    )
}

// Property: a step into a tuple field inserts at that index, and a later step reads it by index.
// Reaches: build_first runs before build_second, so the second step finds field 0.
#[test]
fn tuple_field_steps_build_the_record() {
    assert_eq!(
        Pair::builder()
            .build_first()
            .build_second()
            .finalize_build(),
        Pair(7, "after 7".to_owned()),
    );
}

#[derive(Debug, PartialEq, CgpData)]
pub struct Token {
    pub r#type: String,
}

#[cgp_fn]
#[builder(r#type => build_type)]
pub fn token_type(&self, kind: &str) -> String {
    kind.to_owned()
}

// Property: a step into a field written as a raw identifier inserts into that field, whose tag the
//   derive takes from the identifier without `r#`.
// Reaches: Token's only field is `r#type`, so the chain finishes only when the step inserted it.
#[test]
fn raw_field_step_builds_the_record() {
    assert_eq!(
        Token::builder().build_type("word").finalize_build(),
        Token {
            r#type: "word".to_owned(),
        },
    );
}

#[derive(Debug, PartialEq, CgpData)]
pub struct Total {
    pub size: u32,
}

#[cgp_fn]
#[builder(size => build_size)]
pub fn sum_total<T: Default + Into<u32>>(&self, (base, extra): (u32, u32), mut scale: u32) -> u32 {
    scale += 1;
    (base + extra) * scale + T::default().into()
}

// Property: a generic source gives its parameters to the step's trait, and an argument written
//   as a tuple pattern or with `mut` binds in the source as written.
// Reaches: the step's trait is generic, so the call names the parameter through its trait path.
#[test]
fn generic_source_with_pattern_arguments_builds_the_record() {
    let built =
        <__PartialTotal<IsNothing> as BuildSize<u8>>::build_size(Total::builder(), (1, 2), 1);

    assert_eq!(built.finalize_build(), Total { size: 6 });
}

#[derive(CgpData)]
pub struct Limits {
    pub low: u32,
    pub high: u32,
}

#[cgp_fn]
#[builder(.. => init_limits)]
pub fn parse_limits(text: &str) -> Limits {
    let (low, high) = text.split_once('-').unwrap_or((text, text));

    Limits {
        low: low.parse().unwrap_or(0),
        high: high.parse().unwrap_or(0),
    }
}

#[derive(Debug, PartialEq, CgpData)]
pub struct Range {
    pub low: u32,
    pub high: u32,
}

// Property: a record-form initializer inserts every field of the returned record into an empty
//   partial record.
// Reaches: "2-9" splits into both bounds.
#[test]
fn record_initializer_starts_the_chain() {
    assert_eq!(
        Range::init_limits("2-9").finalize_build(),
        Range { low: 2, high: 9 },
    );
}

#[derive(Debug, PartialEq, CgpData)]
pub struct Port {
    pub port: u16,
}

#[cgp_fn(ReadPort)]
#[handle_error]
#[builder(port => build_port)]
pub fn read_port_number(&self, text: &str) -> Result<u16, Error> {
    let port = text.trim().parse::<u16>().raise_error::<ParseIntError>()?;
    Ok(port)
}

delegate_components! {
    Port {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        @ErrorRaiserComponent.String: RaiseFrom,
        @ErrorRaiserComponent.ParseIntError: DisplayError,
    }
}

// Concern: `#[handle_error]` adds the `Error` import to the source, and a custom trait name
//   replaces the function's; a step that missed either would not compile or would call the wrong
//   trait.
// Handled: the step copies the source's imports after `#[handle_error]` adds its own, and calls
//   the source through the trait that `#[cgp_fn(ReadPort)]` names.
// Property: the step inserts the parsed port, and returns the error that the context's raiser
//   builds for text that fails to parse.
// Reaches: " 8080" parses, and "port" does not.
#[test]
fn handle_error_source_with_a_custom_trait_name() {
    assert_eq!(
        Port::builder()
            .build_port(" 8080")
            .map(FinalizeBuild::finalize_build),
        Ok(Port { port: 8080 }),
    );
    // DisplayError raises the `ParseIntError`'s `Display` text, which the standard library
    // gives for a non-digit as "invalid digit found in string".
    assert_eq!(
        Port::builder().build_port("port").err(),
        Some("invalid digit found in string".to_owned()),
        "the step returns the raised error",
    );
}

pub mod aliased_result {
    use cgp::prelude::*;

    /// A one-argument alias that takes the name `Result`, as `anyhow::Result` does.
    pub type Result<T> = core::result::Result<T, String>;

    #[cgp_fn]
    #[builder(level => build_level)]
    pub fn read_level(&self, text: &str) -> core::result::Result<u8, String> {
        text.trim()
            .parse()
            .map_err(|_| format!("bad level in {text:?}"))
    }

    pub fn level_alias_in_scope() -> Result<()> {
        Ok(())
    }
}

#[derive(Debug, PartialEq, CgpData)]
pub struct Level {
    pub level: u8,
}

// Concern: a step that rebuilt its return type as a bare `Result<Self::Output, E>` would name the
//   module's one-argument `Result` alias instead of the source's `core::result::Result`.
// Handled: the step keeps the source's own path to `Result`, and its body names
//   `::core::result::Result::Ok`.
// Property: the step inserts the parsed level, and returns the source's error unchanged.
// Reaches: " 3" parses, and "high" does not.
#[test]
fn qualified_result_source_ignores_a_result_alias() {
    use aliased_result::BuildLevel;

    assert_eq!(
        Level::builder()
            .build_level(" 3")
            .map(FinalizeBuild::finalize_build),
        Ok(Level { level: 3 }),
    );
    assert_eq!(
        Level::builder().build_level("high").err(),
        Some("bad level in \"high\"".to_owned()),
    );
}
