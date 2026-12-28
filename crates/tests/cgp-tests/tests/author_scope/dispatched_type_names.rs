//! A dispatched trait takes associated types of any name, also of one from which the walk derives
//! a parameter of its own, as `Value` for `__Value__`.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/dispatch.md.

/// Defines a module `$module` whose dispatched traits import, own, or do both with a type called
/// `$Name`, and a test that calls each through an enum.
macro_rules! dispatch_with_a_type_called {
    ($module:ident, $Name:ident) => {
        mod $module {
            use cgp::core::component::UseDispatch;
            use cgp::prelude::*;

            pub struct Circle(pub u8);
            pub struct Square(pub u8);

            #[derive(CgpData)]
            pub enum Shape {
                Circle(Circle),
                Square(Square),
            }

            pub trait HasOutputType {
                type $Name;
            }

            impl HasOutputType for Circle {
                type $Name = u8;
            }

            impl HasOutputType for Square {
                type $Name = u8;
            }

            impl HasOutputType for Shape {
                type $Name = u8;
            }

            /// The type is imported, under receiver dispatch.
            #[cgp_component(SideReader)]
            #[derive_dispatch]
            #[use_type(HasOutputType.$Name)]
            pub trait CanReadSide {
                fn read_side(#[dispatch] &self) -> $Name;
            }

            impl CanReadSide for Circle {
                fn read_side(&self) -> u8 {
                    self.0
                }
            }

            impl CanReadSide for Square {
                fn read_side(&self) -> u8 {
                    self.0 + 100
                }
            }

            /// One type is imported, and another of the same name is the trait's own. A signature
            /// that names both is ambiguous to Rust, with and without the attribute.
            #[cgp_component(SideSplitter)]
            #[derive_dispatch]
            #[use_type(HasOutputType.{$Name as Imported})]
            pub trait CanSplitSide {
                type $Name;

                fn split_side(#[dispatch] &self) -> Imported;
            }

            impl CanSplitSide for Circle {
                type $Name = u16;

                fn split_side(&self) -> u8 {
                    self.0 / 2
                }
            }

            impl CanSplitSide for Square {
                type $Name = u16;

                fn split_side(&self) -> u8 {
                    self.0 / 4
                }
            }

            delegate_components! {
                Shape {
                    [SideReaderComponent, SideSplitterComponent]: UseDispatch,
                }
            }

            /// The type is the trait's own, under argument dispatch.
            #[cgp_component(Measurer)]
            #[derive_dispatch]
            pub trait CanMeasure<Item> {
                type $Name;

                fn measure(&self, #[dispatch] item: &Item) -> Self::$Name;
            }

            #[cgp_impl(new MeasureSide)]
            impl Measurer<Circle> {
                type $Name = u32;

                fn measure(&self, item: &Circle) -> u32 {
                    item.0.into()
                }
            }

            #[cgp_impl(MeasureSide)]
            impl Measurer<Square> {
                type $Name = u32;

                fn measure(&self, item: &Square) -> u32 {
                    u32::from(item.0) + 1000
                }
            }

            pub struct App;

            delegate_components! {
                App {
                    open MeasurerComponent;

                    @MeasurerComponent.[Circle, Square]: MeasureSide,
                    @MeasurerComponent.Shape: UseDispatch,
                }
            }

            /// The type is a plain trait's own.
            #[cgp_auto_dispatch]
            pub trait HasLabel {
                type $Name;

                fn label(&self) -> Self::$Name;
            }

            impl HasLabel for Circle {
                type $Name = &'static str;

                fn label(&self) -> &'static str {
                    "circle"
                }
            }

            impl HasLabel for Square {
                type $Name = &'static str;

                fn label(&self) -> &'static str {
                    "square"
                }
            }

            #[test]
            fn each_trait_reaches_the_payload() {
                let circle = Shape::Circle(Circle(6));
                let square = Shape::Square(Square(8));

                assert_eq!((circle.read_side(), square.read_side()), (6, 108));
                assert_eq!((circle.split_side(), square.split_side()), (3, 2));
                assert_eq!((App.measure(&circle), App.measure(&square)), (6, 1008));
                assert_eq!((circle.label(), square.label()), ("circle", "square"));
            }
        }
    };
}

// Property: for every name that an expansion derives a walk's or an impl's parameter from, and
//   for one that it does not, a dispatched trait with an associated type of that name calls the
//   provider of the variant's payload.
// Inputs: every fixed parameter of the walk, the dispatched parameter of a plain trait, and the
//   context of a component, each for an imported type, an own type, and both at once.
dispatch_with_a_type_called!(value, Value);
dispatch_with_a_type_called!(tag, Tag);
dispatch_with_a_type_called!(rest, Rest);
dispatch_with_a_type_called!(inner, Inner);
dispatch_with_a_type_called!(extractor, Extractor);
dispatch_with_a_type_called!(variants, Variants);
dispatch_with_a_type_called!(context, Context);
dispatch_with_a_type_called!(other, Other);
