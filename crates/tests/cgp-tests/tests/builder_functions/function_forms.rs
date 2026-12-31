//! A builder step keeps its source function's form: a sync or async source, a plain or `Result`
//! return, and a `&self` or `&mut self` receiver each give the step the matching method. The step
//! also repeats the predicates that `#[extend_where]` puts on the function's trait.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/builder.md.

use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_fn;
use futures::executor::block_on;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub size: u32,
}

#[cgp_fn]
#[builder(config => build_plain)]
pub fn plain_config(&self, size: u32) -> Config {
    Config { size }
}

#[cgp_fn]
#[builder(config => build_fallible)]
pub fn fallible_config(&self, size: u32) -> Result<Config, String> {
    if size == 0 {
        return Err("size is zero".to_owned());
    }

    Ok(Config { size })
}

#[cgp_fn]
#[async_trait]
#[builder(config => build_async)]
pub async fn async_config(&self, size: u32) -> Config {
    Config { size }
}

#[cgp_fn]
#[async_trait]
#[builder(config => build_async_fallible)]
pub async fn async_fallible_config(&self, size: u32) -> Result<Config, String> {
    if size == 0 {
        return Err("size is zero".to_owned());
    }

    Ok(Config { size })
}

#[cgp_fn]
#[builder(config => build_from_mut)]
pub fn mut_config(&mut self, size: u32) -> Config {
    Config { size }
}

#[derive(Debug, PartialEq, CgpData)]
pub struct App {
    pub config: Config,
}

fn app(size: u32) -> App {
    App {
        config: Config { size },
    }
}

// Property: for each source form, the step on App::builder() returns the record holding the
//   source's value, wrapped as the source wraps it: plain for a plain source, `Ok` for a `Result`
//   source, and the same after `.await` for an async source.
// Reaches: a size of 3 passes the fallible sources' check.
#[test]
fn each_source_form_builds_the_record() {
    assert_eq!(App::builder().build_plain(3).finalize_build(), app(3));
    assert_eq!(
        App::builder()
            .build_fallible(3)
            .map(FinalizeBuild::finalize_build),
        Ok(app(3)),
    );
    assert_eq!(
        block_on(App::builder().build_async(3)).finalize_build(),
        app(3),
    );
    assert_eq!(
        block_on(App::builder().build_async_fallible(3)).map(FinalizeBuild::finalize_build),
        Ok(app(3)),
    );
    assert_eq!(App::builder().build_from_mut(3).finalize_build(), app(3));
}

// Property: for each fallible form, the step returns the source's error unchanged.
// Reaches: a size of 0 fails the fallible sources' check.
#[test]
fn each_fallible_form_returns_the_source_error() {
    assert_eq!(
        App::builder().build_fallible(0).err(),
        Some("size is zero".to_owned()),
    );
    assert_eq!(
        block_on(App::builder().build_async_fallible(0)).err(),
        Some("size is zero".to_owned()),
    );
}

// Shows: the step's trait `BuildConverted<Size>` and its impl each have the function's predicate
//   `Size: Clone + Into<u32>`, once.
snapshot_cgp_fn! {
    #[cgp_fn]
    #[builder(config => build_converted)]
    #[extend_where(Size: Clone + Into<u32>)]
    pub fn converted_config<Size>(&self, size: &Size) -> Config {
        Config { size: size.clone().into() }
    }

    expand_converted_config(output, only: ["BuildConverted"]) {
        insta::assert_snapshot!(output, @"
        ///The builder step `build_converted`, which inserts the value of `converted_config`.
        pub trait BuildConverted<
            Size,
        >: IsFieldBuilderStep<
                Symbol<
                    6,
                    Chars<'c', Chars<'o', Chars<'n', Chars<'f', Chars<'i', Chars<'g', Nil>>>>>>,
                >,
            >
        where
            Size: Clone + Into<u32>,
        {
            ///The partial record after this step.
            type Output;
            ///Runs `converted_config` and inserts its value into the record.
            fn build_converted(self, __arg0__: &Size) -> Self::Output;
        }
        impl<__Context__, Size, __Output__> BuildConverted<Size> for __Context__
        where
            Size: Clone + Into<u32>,
            __Context__: ConvertedConfig<Size>,
            __Context__: BuildField<
                Symbol<
                    6,
                    Chars<'c', Chars<'o', Chars<'n', Chars<'f', Chars<'i', Chars<'g', Nil>>>>>>,
                >,
                Value = Config,
                Output = __Output__,
            >,
        {
            ///The partial record after this step.
            type Output = __Output__;
            fn build_converted(self, __arg0__: &Size) -> Self::Output {
                let __context__ = self;
                let __value__ = <__Context__ as ConvertedConfig<
                    Size,
                >>::converted_config(&__context__, __arg0__);
                <__Context__ as BuildField<
                    Symbol<
                        6,
                        Chars<
                            'c',
                            Chars<'o', Chars<'n', Chars<'f', Chars<'i', Chars<'g', Nil>>>>>,
                        >,
                    >,
                >>::build_field(__context__, ::core::marker::PhantomData, __value__)
            }
        }
        ");
    }
}

#[cgp_type]
pub trait HasSizeType {
    type Size;
}

#[cgp_fn]
#[builder(config => init_abstract)]
#[use_type(HasSizeType.Size)]
#[extend_where(Size: Into<u32>)]
pub fn abstract_config(size: Size) -> Config {
    Config { size: size.into() }
}

delegate_components! {
    App {
        SizeTypeProviderComponent: UseType<u8>,
    }
}

// Property: for every function with `#[extend_where]`, the step takes each argument that meets the
//   predicate, and inserts the function's value. The predicate may be on a parameter or on an
//   imported type.
#[test]
fn a_step_repeats_the_predicates_of_its_function() {
    assert_eq!(
        App::builder().build_converted(&3_u16).finalize_build(),
        app(3)
    );
    assert_eq!(App::init_abstract(3).finalize_build(), app(3));
}
