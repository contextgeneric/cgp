//! An expansion means Rust's own names where the module has others, as beside the alias
//! `use std::io::Result;`.
//!
//! See cgp-knowledge-base/cgp/implementation/README.md.
#![allow(dead_code, non_upper_case_globals)]

use std::io::Result;

use cgp::core::component::WithProvider;
use cgp::core::field::impls::UseField;
use cgp::core::field::traits::{ExtractField, FinalizeBuild, HasBuilder, HasExtractor};
use cgp::prelude::*;

/// Names that an expansion must not mean.
pub struct Ok;
pub struct Err;
pub trait AsRef {}
pub trait AsMut {}
pub const value: u8 = 3;
pub const extractor: u8 = 4;

#[derive(CgpData)]
pub struct Point {
    pub x: u8,
    pub y: u8,
}

#[derive(CgpData, Debug, PartialEq)]
pub enum Shape {
    Circle(u8),
    Square(u16),
    Empty,
}

#[cgp_getter]
pub trait HasItems {
    fn items(&self) -> &[u8];
}

#[cgp_getter]
pub trait HasItemsMut {
    fn items_mut(&mut self) -> &mut [u8];
}

#[derive(HasField)]
pub struct App {
    pub bytes: Vec<u8>,
}

delegate_components! {
    App {
        [ItemsGetterComponent, ItemsMutGetterComponent]: WithProvider<UseField<Symbol!("bytes")>>,
    }
}

fn length(shape: &Shape) -> Result<usize> {
    std::result::Result::Ok(match shape {
        Shape::Circle(_) => 1,
        _ => 0,
    })
}

// Property: an enum in a module with such names is taken apart and built again.
#[test]
fn an_enum_extracts_beside_an_own_result() {
    assert_eq!(length(&Shape::Circle(2)).unwrap(), 1);

    let circle = Shape::Circle(2)
        .to_extractor()
        .extract_field(PhantomData::<Symbol!("Circle")>);
    assert_eq!(circle.ok(), Some(2));

    let rest = Shape::Square(7)
        .to_extractor()
        .extract_field(PhantomData::<Symbol!("Circle")>)
        .map(|_| ())
        .unwrap_err();
    let square = rest.extract_field(PhantomData::<Symbol!("Square")>);
    assert_eq!(square.ok(), Some(7));

    assert_eq!(
        Shape::from_extractor(Shape::Empty.to_extractor()),
        Shape::Empty
    );
}

// Property: a record in such a module is built field by field.
#[test]
fn a_record_builds_beside_an_own_value() {
    use cgp::core::field::traits::BuildField;

    let point = Point::builder()
        .build_field(PhantomData::<Symbol!("x")>, 1)
        .build_field(PhantomData::<Symbol!("y")>, 2)
        .finalize_build();
    assert_eq!((point.x, point.y), (1, 2));
}

// Property: a slice getter through `WithProvider` reads its field in such a module.
#[test]
fn a_slice_getter_reads_beside_an_own_as_ref() {
    let mut app = App { bytes: vec![1] };
    app.items_mut()[0] = 5;
    assert_eq!(app.items(), [5]);
}
