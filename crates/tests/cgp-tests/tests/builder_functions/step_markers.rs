//! The builder-step markers: each trait that `#[builder]` and `#[cgp_builder]` generate takes a
//! marker supertrait, `IsFieldBuilderStep<Tag>` for a field step, `IsRecordBuilderStep<Record>`
//! for a record step, and `IsCompositeBuilderStep` for a composite, so tools can recognize a step
//! and the field or record it builds. Each marker's blanket impl makes its bound hold for every
//! type, so the marker adds no requirement. The expansion snapshots of `field_step`,
//! `initializer_step`, `record_step`, `module_step`, and the composites pin each marker; this
//! file checks that the markers compile in every kind of step and hold for every type.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/builder.md.

use core::marker::PhantomData;

use cgp::core::field::traits::{IsCompositeBuilderStep, IsFieldBuilderStep, IsRecordBuilderStep};
use cgp::prelude::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub name: String,
}

#[derive(Debug, PartialEq)]
pub struct Database {
    pub url: String,
}

#[derive(CgpData)]
pub struct Storage {
    pub database: Database,
}

#[cgp_fn]
#[builder(config => init_config)]
pub fn parse_config(text: &str) -> Config {
    Config {
        name: text.to_owned(),
    }
}

#[cgp_fn]
#[builder(database => build_database)]
pub fn open_database(&self, #[implicit] config: &Config) -> Database {
    Database {
        url: format!("db://{}", config.name),
    }
}

#[cgp_fn]
#[builder(.. => build_storage)]
pub fn open_storage(&self, #[implicit] config: &Config) -> Storage {
    Storage {
        database: Database {
            url: format!("store://{}", config.name),
        },
    }
}

#[cgp_builder]
#[use_builder(InitConfig => WithConfig, BuildDatabase => Built)]
pub fn start_app(text: &str) -> Built {
    Self::init_config(text).build_database()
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

pub fn field_step_marker<T: ?Sized + IsFieldBuilderStep<Tag>, Tag>(_tag: PhantomData<Tag>) {}

pub fn record_step_marker<T: ?Sized + IsRecordBuilderStep<Record>, Record>(
    _record: PhantomData<Record>,
) {
}

pub fn composite_step_marker<T: ?Sized + IsCompositeBuilderStep>() {}

// Concern: a record step whose record is a module type names the module trait's associated type
//   in its marker, as `IsRecordBuilderStep<<Self as Reports>::Summary>`, which is not well formed
//   unless the step's trait also has the module trait as a supertrait.
// Handled: `#[cgp_module]` gives such a step's trait the module trait as a supertrait, so
//   `reports` above compiles; without that supertrait, the module fails with `E0277` on `Self`.
// Reaches: `open_summary` takes no argument that names a module type, so only its record decides
//   the supertrait.
pub fn module_record_step_names_its_record<T: BuildSummary>() {
    record_step_marker::<T, <T as reports::Reports>::Summary>(PhantomData);
}

// Property: for all T and Tag, `T: IsFieldBuilderStep<Tag>`, `T: IsRecordBuilderStep<Tag>`, and
//   `T: IsCompositeBuilderStep`, sized or not, so a marker bound never fails.
// Reaches: `u32`, `str`, and the trait objects implement no builder trait, so only the blanket
//   impls can satisfy the bounds; the trait objects also show that each marker is dyn compatible.
#[test]
fn markers_hold_for_every_type() {
    field_step_marker::<u32, Symbol!("database")>(PhantomData);
    record_step_marker::<str, Storage>(PhantomData);
    composite_step_marker::<dyn IsFieldBuilderStep<Symbol!("config")>>();
    record_step_marker::<dyn IsCompositeBuilderStep, u8>(PhantomData);
}
