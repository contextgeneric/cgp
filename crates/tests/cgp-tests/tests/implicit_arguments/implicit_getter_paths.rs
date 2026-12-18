//! Named getters that read a differently named or nested field:
//! `CloneField<UseField<...>>`, `CopyField<ChainGetters<...>>`, and a borrowed
//! `ChainGetters` read through `FieldGetter`.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp::core::field::impls::{ChainGetters, CloneField, CopyField, UseField};
use cgp::prelude::*;

type ConfigHost = ChainGetters<Product![UseField<Symbol!("config")>, UseField<Symbol!("host")>,]>;
type ConfigPort = ChainGetters<Product![UseField<Symbol!("config")>, UseField<Symbol!("port")>,]>;

#[cgp_fn]
pub fn first_greeting(
    &self,
    #[implicit(CloneField<UseField<Symbol!("first_name")>>)] name: String,
) -> String {
    format!("Hello, {name}!")
}

#[cgp_fn]
pub fn address(
    &self,
    #[implicit(CloneField<ConfigHost>)] host: String,
    #[implicit(CopyField<ConfigPort>)] port: u16,
) -> String {
    format!("{host}:{port}")
}

#[cgp_fn]
pub fn host_len(&self, #[implicit(ConfigHost)] host: &String) -> usize {
    host.len()
}

#[derive(HasField)]
pub struct Person {
    pub first_name: String,
}

#[derive(HasField)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

#[derive(HasField)]
pub struct Server {
    pub config: Config,
}

// Property: for all contexts with a nested or differently named field of type T,
// a getter that names its path binds that field.
// Relies on: `UseField`'s and `ChainGetters`' `FieldGetter` impls and their tests.
// Reaches: Person lacks a field named `name` and Server lacks a field named `host`,
// so only the getter path supplies each value.
#[test]
fn named_getters_read_renamed_and_nested_fields() {
    let person = Person {
        first_name: "Ada".to_owned(),
    };
    assert_eq!(person.first_greeting(), "Hello, Ada!");

    let server = Server {
        config: Config {
            host: "localhost".to_owned(),
            port: 8080,
        },
    };
    assert_eq!(server.address(), "localhost:8080");
    assert_eq!(server.host_len(), 9);
}
