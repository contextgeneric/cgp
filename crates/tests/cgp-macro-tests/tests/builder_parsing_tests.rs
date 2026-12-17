//! Entrypoint for tests of the parsing that builder steps and composite builders share: the
//! return shape of a source function, the `#[builder]` attribute, the `#[use_builder]` chains and
//! their predicates, a step's signature and call, and the trait declaration of a method with `mut`
//! patterns.
#![allow(dead_code)]

pub mod builder_parsing;
