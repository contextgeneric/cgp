//! The shared fixture of the ported cases: `FooBar`, an extensible enum over the unit structs `Foo`
//! and `Bar`, as `auto_dispatch/types.rs` defines it. Each case wires its own component on
//! `FooBar` to `UseDispatch`.

use cgp::prelude::*;

#[derive(Debug, PartialEq)]
pub struct Foo;
#[derive(Debug, PartialEq)]
pub struct Bar;

#[derive(Debug, CgpVariant)]
pub enum FooBar {
    Foo(Foo),
    Bar(Bar),
}
