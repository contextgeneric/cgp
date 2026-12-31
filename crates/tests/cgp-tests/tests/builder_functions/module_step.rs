//! Steps in a module: `#[builder]` on a `pub` function of a `#[cgp_module]` generates a step over
//! the module trait, which calls the function through that trait. A module type in the step's
//! signature names the module trait, which the step's trait then takes as a supertrait.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/builder.md.

use cgp::core::error::ErrorTypeProviderComponent;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_module;
use futures::executor::block_on;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub size: u32,
}

#[derive(Debug, PartialEq)]
pub struct Cache {
    pub capacity: u32,
}

// Shows: inside the module, after the module trait `CacheSetup` and its impl, a trait
//   `BuildCache: IsFieldBuilderStep<Symbol!("cache")>` with `type Output` and
//   `fn build_cache(self) -> Self::Output`, without the module trait as a supertrait; its impl
//   requires `__Context__: CacheSetup` and
//   `__Context__: BuildField<Symbol!("cache"), Value = Cache, Output = __Output__>`, and its body
//   calls `<__Context__ as CacheSetup>::open_cache(&__context__)`, then `BuildField::build_field`.
//   The function keeps neither `#[builder]` nor its implicit argument in the trait's method.
snapshot_cgp_module! {
    #[cgp_module]
    pub mod cache_setup {
        use super::{Cache, Config};

        #[builder(cache => build_cache)]
        pub fn open_cache(&self, #[implicit] config: &Config) -> Cache {
            Cache {
                capacity: config.size * 2,
            }
        }
    }

    expand_cache_setup(output) {
        insta::assert_snapshot!(output, @"
        mod cache_setup {
            use super::{Cache, Config};
            ///The trait for the `cache_setup` module.
            pub trait CacheSetup {
                ///The `open_cache` operation.
                fn open_cache(&self) -> Cache;
            }
            impl<__Context__> CacheSetup for __Context__
            where
                Self: HasField<
                    Symbol<
                        6,
                        Chars<
                            'c',
                            Chars<'o', Chars<'n', Chars<'f', Chars<'i', Chars<'g', Nil>>>>>,
                        >,
                    >,
                    Value = Config,
                >,
            {
                fn open_cache(&self) -> Cache {
                    let config: &Config = HasField::get_field(
                        self,
                        ::core::marker::PhantomData::<
                            Symbol<
                                6,
                                Chars<
                                    'c',
                                    Chars<
                                        'o',
                                        Chars<'n', Chars<'f', Chars<'i', Chars<'g', Nil>>>>,
                                    >,
                                >,
                            >,
                        >,
                    );
                    Cache { capacity: config.size * 2 }
                }
            }
            ///The builder step `build_cache`, which inserts the value of `open_cache`.
            pub trait BuildCache: IsFieldBuilderStep<
                    Symbol<5, Chars<'c', Chars<'a', Chars<'c', Chars<'h', Chars<'e', Nil>>>>>>,
                > {
                ///The partial record after this step.
                type Output;
                ///Runs `open_cache` and inserts its value into the record.
                fn build_cache(self) -> Self::Output;
            }
            impl<__Context__, __Output__> BuildCache for __Context__
            where
                __Context__: CacheSetup,
                __Context__: BuildField<
                    Symbol<5, Chars<'c', Chars<'a', Chars<'c', Chars<'h', Chars<'e', Nil>>>>>>,
                    Value = Cache,
                    Output = __Output__,
                >,
            {
                ///The partial record after this step.
                type Output = __Output__;
                fn build_cache(self) -> Self::Output {
                    let __context__ = self;
                    let __value__ = <__Context__ as CacheSetup>::open_cache(&__context__);
                    <__Context__ as BuildField<
                        Symbol<
                            5,
                            Chars<'c', Chars<'a', Chars<'c', Chars<'h', Chars<'e', Nil>>>>>,
                        >,
                    >>::build_field(__context__, ::core::marker::PhantomData, __value__)
                }
            }
        }
        pub use cache_setup::*;
        ");
    }
}

#[cgp_module]
pub mod config_setup {
    use super::Config;

    /// Parses a size, as an initializer that starts the build.
    #[builder(config => init_config)]
    pub fn parse_config(text: &str) -> Config {
        Config {
            size: text.trim().parse().unwrap_or(0),
        }
    }
}

#[derive(Debug, PartialEq, CgpData)]
pub struct App {
    pub config: Config,
    pub cache: Cache,
}

// Property: for all text, App::init_config(text) followed by build_cache builds the App whose
//   config holds parse_config's value and whose cache holds open_cache's value for that config.
// Relies on: the field and initializer steps of `#[cgp_fn]` sources (field_step.rs,
//   initializer_step.rs), whose generator the module steps share.
// Reaches: init_config runs on App, which implements ConfigSetup without requirements, and
//   build_cache runs on the partial record with `config` present, which CacheSetup's implicit
//   read needs.
#[test]
fn module_steps_build_the_record() {
    let app = App::init_config(" 3 ").build_cache().finalize_build();

    assert_eq!(
        app,
        App {
            config: Config { size: 3 },
            cache: Cache { capacity: 6 },
        },
    );
}

// A module type over an abstract type as a step's value, and as a step's argument.
pub mod module_types {
    use super::*;

    #[cgp_module]
    #[use_type(HasErrorType.Error)]
    pub mod reports {
        use cgp::prelude::HasErrorType;

        #[derive(Debug, PartialEq)]
        pub struct Report {
            pub last_error: Option<Error>,
        }

        #[builder(report => build_empty_report)]
        pub fn empty_report(&self) -> Report {
            Report { last_error: None }
        }

        #[builder(report => build_report_from)]
        pub fn take_report(&self, report: Report) -> Report {
            report
        }
    }

    #[derive(Debug, PartialEq, CgpData)]
    pub struct Ledger {
        pub report: Report<Ledger>,
    }

    delegate_components! {
        Ledger {
            ErrorTypeProviderComponent: UseType<String>,
        }
    }

    // Property: a step whose value is a module type over the context's abstract types inserts it
    //   into a field of the target's type, since the partial record shares the target's abstract
    //   types.
    // Relies on: the forwarding of Ledger's wiring to its partial record, which gives the partial
    //   record Ledger's `Error`.
    // Reaches: the partial record starts with `report` absent, which BuildField needs.
    #[test]
    fn module_type_is_a_step_value() {
        let ledger = Ledger::builder().build_empty_report().finalize_build();

        assert_eq!(ledger.report, Report::<Ledger> { last_error: None });
    }

    // A composite whose `#[use_type]` imports a module type, which bounds every step output.
    #[cgp_builder]
    #[use_type(Reports.Report)]
    #[use_builder(BuildEmptyReport => Built)]
    pub fn build_reported(self) -> Built {
        self.build_empty_report()
    }

    // Property: a composite's `#[use_type]` import of a module type over the context's abstract
    //   types bounds its output, as the design report assumed, since a partial record shares the
    //   target's abstract types.
    // Reaches: the composite's only step builds the `report` field.
    #[test]
    fn module_type_import_bounds_a_composite_output() {
        let ledger = Ledger::builder().build_reported().finalize_build();

        assert_eq!(ledger.report, Report::<Ledger> { last_error: None });
    }

    // Concern: the step's trait declares the argument as the module trait's projection, which
    //   the trait could not name without the module trait as its supertrait.
    // Handled: the rewrite of a step's signature writes `<Self as Reports>::Report` and the step's
    //   trait takes `Reports` as its supertrait.
    // Property: a step's argument of a module type takes the target's value of that type, which
    //   the step inserts unchanged.
    #[test]
    fn module_type_is_a_step_argument() {
        let ledger = Ledger::builder()
            .build_report_from(Report::<Ledger> {
                last_error: Some("late".to_owned()),
            })
            .finalize_build();

        assert_eq!(
            ledger.report,
            Report::<Ledger> {
                last_error: Some("late".to_owned()),
            },
        );
    }
}

// A module with `#[generics]` and an async function.
pub mod generic_async {
    use cgp::core::field::traits::BuildField;

    use super::*;

    #[cgp_module]
    #[generics(T: Default)]
    pub mod defaults {
        #[builder(value => build_default_value)]
        pub fn default_value(&self) -> T {
            T::default()
        }
    }

    #[cgp_module]
    #[async_trait]
    pub mod loaders {
        use cgp::prelude::async_trait;

        #[builder(count => load_count)]
        pub async fn fetch_count(&self, #[implicit] value: &u32) -> u64 {
            u64::from(*value) + 1
        }
    }

    #[derive(Debug, PartialEq, CgpData)]
    pub struct Counter {
        pub value: u32,
        pub count: u64,
    }

    // Property: a step of a generic module inserts its function's value at the type its field
    //   names.
    // Reaches: build_default_value infers `T = u32` from BuildField's `Value`.
    #[test]
    fn generic_module_step_infers_its_parameter() {
        let counter = Counter::builder()
            .build_default_value()
            .build_field(PhantomData::<Symbol!("count")>, 7)
            .finalize_build();

        assert_eq!(counter, Counter { value: 0, count: 7 });
    }

    // Property: an async module step inserts its function's value once its future completes.
    // Reaches: load_count reads `value`, which the partial record holds.
    #[test]
    fn async_module_step_inserts_the_awaited_value() {
        let counter = block_on(
            Counter::builder()
                .build_field(PhantomData::<Symbol!("value")>, 5)
                .load_count(),
        )
        .finalize_build();

        assert_eq!(counter, Counter { value: 5, count: 6 });
    }
}

// A `#[handle_error]` module, whose error import reaches the step, and a step under `#[cfg]`.
pub mod error_and_cfg {
    use cgp::core::error::{
        ErrorRaiserComponent, ErrorRaiserWithContextComponent, RaiseErrorWithoutContext,
    };
    use cgp::core::field::traits::BuildField;
    use cgp::extra::error::RaiseFrom;

    use super::*;

    #[cgp_module]
    #[handle_error]
    #[uses(CanRaiseError<String>)]
    pub mod checked_setup {
        use cgp::prelude::CanRaiseError;

        use super::{Cache, Config};

        #[builder(cache => build_checked_cache)]
        pub fn checked_cache(&self, #[implicit] config: &Config) -> Result<Cache, Error> {
            if config.size == 0 {
                return Err(Self::raise_error("an empty cache".to_owned()));
            }

            Ok(Cache {
                capacity: config.size,
            })
        }

        // Concern: a step that missed the function's `#[cfg]` would call `missing_cache`, which
        //   the module trait then lacks, and the module would fail to compile.
        // Handled: the step's trait and impl take the function's `#[cfg]`.
        #[cfg(any())]
        #[builder(cache => build_missing_cache)]
        pub fn missing_cache(&self) -> Cache {
            Cache { capacity: 0 }
        }
    }

    #[derive(Debug, PartialEq, CgpData)]
    pub struct Checked {
        pub config: Config,
        pub cache: Cache,
    }

    delegate_components! {
        Checked {
            ErrorTypeProviderComponent: UseType<String>,
            ErrorRaiserComponent: RaiseFrom,
            ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        }
    }

    // Property: a step of a `#[handle_error]` module inserts its source's value, or returns its
    //   source's error unchanged; the `Error` that `#[handle_error]` imports reaches the step's
    //   trait.
    // Reaches: size 2 passes the check; size 0 raises the source's error.
    #[test]
    fn handle_error_module_step_returns_the_source_error() {
        let built = Checked::builder()
            .build_field(PhantomData::<Symbol!("config")>, Config { size: 2 })
            .build_checked_cache()
            .map(FinalizeBuild::finalize_build);
        assert_eq!(
            built.map(|checked| checked.cache),
            Ok(Cache { capacity: 2 })
        );

        let error = Checked::builder()
            .build_field(PhantomData::<Symbol!("config")>, Config { size: 0 })
            .build_checked_cache()
            .err();
        assert_eq!(error, Some("an empty cache".to_owned()));
    }
}

// Modules with `#[extend_where]`, whose predicate names a parameter of the module or a module type.
pub mod predicates {
    use super::*;

    #[cgp_module]
    #[generics(Size)]
    #[extend_where(Size: Clone + Into<u32>)]
    pub mod sized_setup {
        use super::Config;

        #[builder(config => build_sized)]
        pub fn sized_config(&self, size: &Size) -> Config {
            Config {
                size: size.clone().into(),
            }
        }
    }

    #[cgp_type]
    pub trait HasUnitType {
        type Unit;
    }

    #[cgp_module]
    #[use_type(HasUnitType.Unit)]
    #[generics(Source)]
    #[extend_where(Source: Into<Amount>)]
    pub mod amount_setup {
        use core::marker::PhantomData;

        use super::{Cache, HasUnitType};

        pub struct Amount {
            pub unit: Unit,
            pub capacity: u32,
            pub source: PhantomData<Source>,
        }

        #[builder(cache => build_measured)]
        pub fn measured_cache(&self, source: Source) -> Cache {
            let amount: Amount = source.into();
            Cache {
                capacity: amount.capacity,
            }
        }
    }

    impl From<u32> for amount_setup_types::Amount<String, u32> {
        fn from(capacity: u32) -> Self {
            Self {
                unit: "MB".to_owned(),
                capacity,
                source: PhantomData,
            }
        }
    }

    #[derive(Debug, PartialEq, CgpData)]
    pub struct Machine {
        pub config: Config,
        pub cache: Cache,
    }

    delegate_components! {
        Machine {
            UnitTypeProviderComponent: UseType<String>,
        }
    }

    // Property: for every predicate of a module, on a parameter or over a module type, the step
    //   takes what its function takes and inserts the function's value.
    // Reaches: `u32` converts into the `Amount` of the partial record, whose `Unit` is Machine's.
    #[test]
    fn a_module_step_repeats_the_predicates_of_its_module() {
        let machine = Machine::builder()
            .build_sized(&3_u16)
            .build_measured(4)
            .finalize_build();

        assert_eq!(
            machine,
            Machine {
                config: Config { size: 3 },
                cache: Cache { capacity: 4 },
            },
        );
    }
}
