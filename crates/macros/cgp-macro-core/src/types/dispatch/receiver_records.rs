use syn::{Error, FnArg, ItemTrait, TraitItem, TraitItemFn};

use crate::types::dispatch::{
    DispatchForm, DispatchMethodRecord, DispatchPosition, DispatchRecords, DispatchTarget,
};

/// The records of a `#[cgp_auto_dispatch]` trait, whose every method dispatches on its receiver.
///
/// Postcondition: on `Ok(records)`, `records.target` is `Receiver`; `records.methods` holds
/// [`receiver_record`] of each method of `item_trait`, in order; `records.associated_types`
/// names the trait's own associated types in order; and `records.imported_types` is empty.
///
/// Errors: those of [`receiver_record`] for the first method that has one.
pub fn receiver_records(item_trait: &ItemTrait) -> syn::Result<DispatchRecords> {
    let mut methods = Vec::new();
    let mut associated_types = Vec::new();

    for item in &item_trait.items {
        match item {
            TraitItem::Fn(method) => methods.push(receiver_record(method)?),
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

/// The record of one method of a `#[cgp_auto_dispatch]` trait, which dispatches on its receiver.
///
/// Postcondition: on `Ok(record)`, the record names the method, at the `Receiver` position, with
/// the receiver's form: `Owned` for `self`, `Ref(l)` for `&'l self`, and `Mut(l)` for
/// `&'l mut self`, with `l` the written lifetime or `None`.
///
/// Errors: a method whose first input is not a receiver, spanned on its signature, and a typed
/// receiver such as `self: Box<Self>`, spanned on the receiver.
pub fn receiver_record(method: &TraitItemFn) -> syn::Result<DispatchMethodRecord> {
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
        Some((_, lifetime)) if receiver.mutability.is_some() => DispatchForm::Mut(lifetime.clone()),
        Some((_, lifetime)) => DispatchForm::Ref(lifetime.clone()),
    };

    Ok(DispatchMethodRecord {
        ident: method.sig.ident.clone(),
        position: DispatchPosition::Receiver,
        form,
    })
}
