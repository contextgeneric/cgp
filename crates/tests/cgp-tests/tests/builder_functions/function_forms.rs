//! A builder step keeps its source function's form: a sync or async source, a plain or `Result`
//! return, and a `&self` or `&mut self` receiver each give the step the matching method.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/builder.md.

use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;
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
