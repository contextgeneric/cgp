use syn::{Error, Ident, Lifetime};

/// What a dispatched trait dispatches on, the same for every method.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DispatchTarget {
    /// Every method dispatches on its receiver, so the trait dispatches on `Self`.
    Receiver,
    /// Every method dispatches on an argument whose type is this type parameter of the trait, or a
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

/// Where the value that a method dispatches on stands among its inputs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DispatchPosition {
    /// In the receiver, or in the context argument that takes its place in a provider trait.
    Receiver,
    /// In the argument at this index among all of the method's inputs. A receiver counts, so the
    /// index is the same in a component's consumer and provider traits.
    Argument(usize),
}

impl DispatchPosition {
    /// The index of the dispatched value among the method's inputs.
    pub fn index(&self) -> usize {
        match self {
            DispatchPosition::Receiver => 0,
            DispatchPosition::Argument(index) => *index,
        }
    }
}

/// What one method of a dispatched trait dispatches on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchMethodRecord {
    /// The method's name.
    pub ident: Ident,
    /// Where the dispatched value stands.
    pub position: DispatchPosition,
    /// How the method takes the dispatched value.
    pub form: DispatchForm,
}

/// What a macro records from a dispatched trait, a `#[derive_dispatch]` component or a
/// `#[cgp_auto_dispatch]` trait.
///
/// Invariant: `methods` holds one record per method of the trait, in the trait's order; every
/// record's position is `Receiver` exactly when `target` is `Receiver`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchRecords {
    /// What every method dispatches on.
    pub target: DispatchTarget,
    /// One record per method, in order.
    pub methods: Vec<DispatchMethodRecord>,
    /// The trait's own associated types, which every variant's provider must agree on.
    pub associated_types: Vec<Ident>,
    /// Under a component's receiver dispatch, the own name of each associated type that the trait
    /// imports with `#[use_type]`, whatever alias the trait writes it as. The walk requires every
    /// payload to share each of these types with the enum. Empty otherwise.
    pub imported_types: Vec<Ident>,
}

impl DispatchRecords {
    /// The record of the method named `ident`, in the trait that the records came from or in a
    /// trait derived from it.
    ///
    /// Errors: a name that no recorded method has, spanned on `ident`.
    pub fn method(&self, ident: &Ident) -> syn::Result<&DispatchMethodRecord> {
        self.methods
            .iter()
            .find(|record| &record.ident == ident)
            .ok_or_else(|| Error::new_spanned(ident, "no dispatch record for this method"))
    }
}
