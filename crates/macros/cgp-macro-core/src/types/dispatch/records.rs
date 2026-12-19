use syn::{Ident, Lifetime};

/// What a `#[derive_dispatch]` trait dispatches on, the same for every method.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum DispatchTarget {
    /// Every method marks its receiver, so the trait dispatches on `Self`.
    #[default]
    Receiver,
    /// Every method marks an argument whose type is this type parameter of the trait, or a
    /// reference to it.
    TypeParam(Ident),
}

/// How a method takes the value it dispatches on, which decides the extractor the walk uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DispatchForm {
    /// By value, `P` or `self`, through `HasExtractor`.
    Owned,
    /// By shared reference, `&P` or `&self`, with its lifetime when written, through
    /// `HasExtractorRef`.
    Ref(Option<Lifetime>),
    /// By exclusive reference, `&mut P` or `&mut self`, with its lifetime when written, through
    /// `HasExtractorMut`.
    Mut(Option<Lifetime>),
}

impl DispatchForm {
    /// Whether the method borrows the value, by shared or exclusive reference.
    pub fn is_borrowed(&self) -> bool {
        !matches!(self, DispatchForm::Owned)
    }
}

/// Where a method's `#[dispatch]` marker stood.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DispatchPosition {
    /// On the receiver.
    Receiver,
    /// On the argument at this index, counting the arguments after the receiver only, so the
    /// index stays the same in the provider trait, whose receiver becomes a `context` argument.
    Argument(usize),
}

/// One method's `#[dispatch]` marker, as the preprocessing step found it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchMethodRecord {
    /// The method's name.
    pub ident: Ident,
    /// Where the marker stood.
    pub position: DispatchPosition,
    /// How the method takes the marked value.
    pub form: DispatchForm,
}

/// Everything the preprocessing step records from a `#[derive_dispatch]` trait.
///
/// Invariant: `methods` holds one record per method of the trait, in the trait's order; every
/// record's position is `Receiver` exactly when `target` is `Receiver`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct DispatchRecords {
    /// What every method dispatches on.
    pub target: DispatchTarget,
    /// One record per method, in order.
    pub methods: Vec<DispatchMethodRecord>,
    /// The trait's own associated types, which every variant's provider must agree on.
    pub associated_types: Vec<Ident>,
    /// Under receiver dispatch, the own name of each associated type that the trait imports with
    /// `#[use_type]`, whatever alias the trait writes it as. The walk requires every payload to
    /// share each of these types with the enum. Empty under argument dispatch.
    pub imported_types: Vec<Ident>,
}
