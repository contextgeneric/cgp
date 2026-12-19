use syn::{Error, FnArg, ItemTrait, TraitItem};

use crate::types::dispatch::{
    DispatchForm, DispatchMethodRecord, DispatchPosition, DispatchRecords, DispatchTarget,
};

/// The records of a `#[cgp_auto_dispatch]` trait, whose every method dispatches on its receiver.
///
/// Postcondition: on `Ok(records)`, `records.target` is `Receiver`; `records.methods` holds one
/// record per method of `item_trait`, in order, each at the `Receiver` position with the
/// receiver's form, `Owned` for `self`, `Ref(l)` for `&'l self`, and `Mut(l)` for `&'l mut self`,
/// with `l` the written lifetime or `None`; `records.associated_types` names the trait's own
/// associated types in order; and `records.imported_types` is empty.
///
/// Errors: a method whose first input is not a receiver, and a typed receiver such as
/// `self: Box<Self>`, each spanned on the method's signature or its receiver.
pub fn receiver_records(item_trait: &ItemTrait) -> syn::Result<DispatchRecords> {
    let mut methods = Vec::new();
    let mut associated_types = Vec::new();

    for item in &item_trait.items {
        match item {
            TraitItem::Fn(method) => {
                let Some(FnArg::Receiver(receiver)) = method.sig.inputs.first() else {
                    return Err(Error::new_spanned(
                        &method.sig,
                        "Dispatcher method must have a self argument",
                    ));
                };

                if receiver.colon_token.is_some() {
                    return Err(Error::new_spanned(
                        receiver,
                        "Dispatcher method receiver must be `self`, `&self`, or `&mut self`",
                    ));
                }

                let form = match &receiver.reference {
                    None => DispatchForm::Owned,
                    Some((_, lifetime)) if receiver.mutability.is_some() => {
                        DispatchForm::Mut(lifetime.clone())
                    }
                    Some((_, lifetime)) => DispatchForm::Ref(lifetime.clone()),
                };

                methods.push(DispatchMethodRecord {
                    ident: method.sig.ident.clone(),
                    position: DispatchPosition::Receiver,
                    form,
                });
            }
            TraitItem::Type(item_type) => associated_types.push(item_type.ident.clone()),
            _ => {}
        }
    }

    Ok(DispatchRecords {
        target: DispatchTarget::Receiver,
        methods,
        associated_types,
        imported_types: Vec::new(),
    })
}
