//! An enum's extractors use the enum's wiring.
//!
//! `#[derive(CgpData)]` and `#[derive(CgpVariant)]` give two impls to each of an enum's extractors,
//! the owned `__Partial{Name}` and the borrowed `__PartialRef{Name}`: a `DelegateComponent` impl
//! that names the enum itself as the `Delegate`, and an `IsProviderFor` impl that forwards to the
//! enum. The checks cover both extractors of an enum with variants and of a variantless enum, whose
//! borrowed extractor lacks the `'__a__` lifetime and the `__R__` selector. The snapshots in
//! `derive_cgp_data` and `derive_cgp_data_empty` pin the impls' text.
//!
//! See cgp-knowledge-base/cgp/reference/derives/derive_cgp_data.md and
//! cgp-knowledge-base/cgp/reference/derives/derive_extract_field.md.

use cgp::core::field::impls::{IsPresent, IsRef, IsVoid};
use cgp::core::field::traits::HasExtractor;
use cgp::prelude::*;

#[cgp_component(Describer)]
pub trait CanDescribe {
    fn describe(&self) -> &'static str;
}

/// Names the context it runs on, so a test can see which context a call reached.
#[cgp_impl(new DescribeContext)]
impl Describer {
    fn describe(&self) -> &'static str {
        core::any::type_name::<Self>()
    }
}

#[derive(CgpVariant)]
pub enum Shape {
    Circle(u32),
    Square(u32),
}

delegate_components! {
    Shape {
        DescriberComponent: DescribeContext,
    }
}

#[derive(CgpData)]
pub enum Never {}

delegate_components! {
    Never {
        DescriberComponent: DescribeContext,
    }
}

// Property: for each extractor of an enum that wires a component, the extractor can use the
//   component, for both the owned and the borrowed extractor, with and without variants.
// Relies on: the provider blanket impls, which need `DelegateComponent` and `IsProviderFor` on
//   the type that delegates, here the extractor.
// Reaches: each check names a concrete extractor type with its markers, so it resolves on that
//   extractor rather than on the enum.
check_components! {
    #[check_trait(CheckOwnedShapeExtractor)]
    __PartialShape<IsPresent, IsVoid> {
        DescriberComponent,
    }
}

check_components! {
    #[check_trait(CheckBorrowedShapeExtractor)]
    __PartialRefShape<'static, IsRef, IsVoid, IsPresent> {
        DescriberComponent,
    }
}

check_components! {
    #[check_trait(CheckOwnedNeverExtractor)]
    __PartialNever {
        DescriberComponent,
    }
}

check_components! {
    #[check_trait(CheckBorrowedNeverExtractor)]
    __PartialRefNever {
        DescriberComponent,
    }
}

// Property: a call on an owned extractor runs the enum's provider with the extractor as its
//   context.
// Relies on: the owned extractor's check above.
// Reaches: `to_extractor` turns the value into the owned extractor before the call.
#[test]
fn owned_extractor_runs_the_enum_provider() {
    let extractor = Shape::Circle(3).to_extractor();

    assert!(
        extractor.describe().contains("__PartialShape"),
        "DescribeContext runs with the extractor as its context, got {}",
        extractor.describe(),
    );
}
