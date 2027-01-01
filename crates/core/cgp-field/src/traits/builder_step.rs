/// Marks the trait of a builder step that `#[builder(field => method)]` generates, with the tag
/// of the field the step builds.
///
/// The blanket impl makes the bound hold for every type, so the marker adds no requirement. A tool
/// can read the marker from the step trait's supertraits to recognize the step and its field.
///
/// See [`#[builder]`](https://contextgeneric.dev/docs/reference/attributes/builder).
pub trait IsFieldBuilderStep<Tag> {}

impl<T: ?Sized, Tag> IsFieldBuilderStep<Tag> for T {}

/// Marks the trait of a builder step that `#[builder(.. => method)]` generates, with the record
/// whose fields the step inserts.
///
/// The blanket impl makes the bound hold for every type, so the marker adds no requirement.
///
/// See [`#[builder]`](https://contextgeneric.dev/docs/reference/attributes/builder).
pub trait IsRecordBuilderStep<Record> {}

impl<T: ?Sized, Record> IsRecordBuilderStep<Record> for T {}

/// Marks the trait of a composite builder step that `#[cgp_builder]` generates.
///
/// The blanket impl makes the bound hold for every type, so the marker adds no requirement.
///
/// See [`#[cgp_builder]`](https://contextgeneric.dev/docs/reference/macros/cgp_builder).
pub trait IsCompositeBuilderStep {}

impl<T: ?Sized> IsCompositeBuilderStep for T {}
