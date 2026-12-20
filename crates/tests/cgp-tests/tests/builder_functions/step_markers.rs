//! The builder-step markers on a `#[cgp_module]` record step: each trait that `#[builder]` and
//! `#[cgp_builder]` generate takes a marker supertrait, `IsFieldBuilderStep<Tag>`,
//! `IsRecordBuilderStep<Record>`, or `IsCompositeBuilderStep`, whose blanket impl holds for every
//! type. The expansion snapshots of `field_step`, `initializer_step`, `record_step`, `module_step`,
//! and the composites pin each marker, and every other test of this target shows that the marker
//! adds no requirement, since each compiles only if its steps' markers hold. This file holds the
//! one case where a marker could fail to compile: a record step whose record is a module type.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md (Builder steps).

use core::marker::PhantomData;

use cgp::core::field::traits::IsRecordBuilderStep;
use cgp::prelude::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub name: String,
}

#[cgp_module]
pub mod reports {
    use cgp::prelude::*;

    use super::Config;

    #[derive(CgpData)]
    pub struct Summary {
        pub title: String,
    }

    #[builder(.. => build_summary)]
    pub fn open_summary(&self, #[implicit] config: &Config) -> Summary {
        Summary {
            title: config.name.clone(),
        }
    }
}

pub fn record_step_marker<T: ?Sized + IsRecordBuilderStep<Record>, Record>(
    _record: PhantomData<Record>,
) {
}

// Concern: a record step whose record is a module type names the module trait's associated type
//   in its marker, as `IsRecordBuilderStep<<Self as Reports>::Summary>`, which is not well formed
//   unless the step's trait also has the module trait as a supertrait.
// Handled: `#[cgp_module]` gives such a step's trait the module trait as a supertrait, so
//   `reports` above compiles; without that supertrait, the module fails with `E0277` on `Self`.
// Reaches: `open_summary` takes no argument that names a module type, so only its record decides
//   the supertrait. The function below compiles only because `BuildSummary` implies `Reports`,
//   which names the record's type.
pub fn module_record_step_names_its_record<T: BuildSummary>() {
    record_step_marker::<T, <T as reports::Reports>::Summary>(PhantomData);
}
