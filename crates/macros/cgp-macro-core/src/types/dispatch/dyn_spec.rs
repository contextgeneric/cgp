use syn::{Error, FnArg, Ident, ItemTrait, Lifetime, Token, TraitItem};

use crate::types::dispatch::{DispatchForm, DispatchRecords, DispatchTarget};

/// Which argument of each method of a `#[derive_dyn_dispatch]` component becomes the receiver of a
/// dyn method.
///
/// Invariant: `param` is a type parameter of the trait; `methods` has one entry for each method, in
/// the trait's order, for an argument of type `&param` or `&mut param`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DynDispatchSpec {
    param: Ident,
    methods: Vec<DynDispatchMethod>,
}

/// The argument of one method that becomes the receiver of its dyn method.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DynDispatchMethod {
    /// The method's name.
    pub ident: Ident,
    /// The argument's index among all of the method's inputs. It is the same in the component's
    /// consumer and provider traits, where the context takes the place of the receiver.
    pub index: usize,
    /// The lifetime of the argument's borrow, when written.
    pub lifetime: Option<Lifetime>,
    /// The `mut` of an argument that is borrowed exclusively.
    pub mutability: Option<Token![mut]>,
}

impl DynDispatchSpec {
    /// Parses what the markers of `item_trait` say.
    ///
    /// Precondition: [`extract_dispatch`](crate::types::attributes::extract_dispatch) returned
    /// `item_trait` and `records` together.
    ///
    /// Errors: a marked receiver, and a marked argument that the method takes by value, each on
    /// that input.
    pub fn parse(item_trait: &ItemTrait, records: &DispatchRecords) -> syn::Result<Self> {
        let mut methods = Vec::new();

        for item in &item_trait.items {
            let TraitItem::Fn(method) = item else {
                continue;
            };

            let record = records.method(&method.sig.ident)?;
            let index = record.position.index();
            let marked = &method.sig.inputs[index];

            let DispatchTarget::TypeParam(param) = &records.target else {
                return Err(marked_receiver_error(marked, &item_trait.ident));
            };

            let (lifetime, mutability) = match &record.form {
                DispatchForm::Owned => return Err(owned_argument_error(marked, param)),
                DispatchForm::Ref(lifetime) => (lifetime.clone(), None),
                DispatchForm::Mut(lifetime) => (lifetime.clone(), Some(Default::default())),
            };

            methods.push(DynDispatchMethod {
                ident: record.ident.clone(),
                index,
                lifetime,
                mutability,
            });
        }

        let DispatchTarget::TypeParam(param) = &records.target else {
            return Err(Error::new_spanned(
                &item_trait.ident,
                "no method of the trait marks an argument",
            ));
        };

        Ok(Self {
            param: param.clone(),
            methods,
        })
    }

    /// The type parameter whose values the trait objects hold.
    pub fn param(&self) -> &Ident {
        &self.param
    }

    /// The entry of the method named `ident`.
    ///
    /// Errors: a name that the trait lacks, spanned on `ident`.
    pub fn method(&self, ident: &Ident) -> syn::Result<&DynDispatchMethod> {
        self.methods
            .iter()
            .find(|method| &method.ident == ident)
            .ok_or_else(|| Error::new_spanned(ident, "no dyn dispatch entry for this method"))
    }

    /// Whether a method borrows its value exclusively, so the pointer needs `DerefMut`.
    pub fn needs_deref_mut(&self) -> bool {
        self.methods
            .iter()
            .any(|method| method.mutability.is_some())
    }
}

/// The rejection of a `#[dispatch]` marker on the receiver of a `#[derive_dyn_dispatch]` trait.
pub fn marked_receiver_error(receiver: &FnArg, trait_ident: &Ident) -> Error {
    Error::new_spanned(
        receiver,
        format!(
            "`#[derive_dyn_dispatch]` dispatches on an argument, not on the receiver; a trait \
             object such as `dyn {trait_ident}` needs no attribute"
        ),
    )
}

fn owned_argument_error(argument: &FnArg, param: &Ident) -> Error {
    Error::new_spanned(
        argument,
        format!(
            "`#[derive_dyn_dispatch]` needs a borrowed `#[dispatch]` argument, `&{param}` or \
             `&mut {param}`, since `UseDynDispatch` reads the value through a pointer"
        ),
    )
}
