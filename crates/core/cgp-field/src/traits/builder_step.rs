/// Marks the trait of a builder step that `#[builder(field => method)]` generates, with the tag
/// of the field the step builds.
///
/// The blanket impl makes the bound hold for every type, so the marker adds no requirement. Tools
/// such as `cargo-cgp` read it from the step trait's supertraits to recognize the step and its
/// field.
pub trait IsFieldBuilderStep<Tag> {}

impl<T: ?Sized, Tag> IsFieldBuilderStep<Tag> for T {}

/// Marks the trait of a builder step that `#[builder(.. => method)]` generates, with the record
/// whose fields the step inserts.
///
/// The blanket impl makes the bound hold for every type, so the marker adds no requirement.
pub trait IsRecordBuilderStep<Record> {}

impl<T: ?Sized, Record> IsRecordBuilderStep<Record> for T {}

/// Marks the trait of a composite builder step that `#[cgp_builder]` generates.
///
/// The blanket impl makes the bound hold for every type, so the marker adds no requirement.
pub trait IsCompositeBuilderStep {}

impl<T: ?Sized> IsCompositeBuilderStep for T {}
