pub mod associated_items;
pub mod generic_parameters;
pub mod impl_trait_positions;
pub mod named_receiver_lifetime;
pub mod nested_impl_trait_argument;
pub mod receivers_by_async;
pub mod typed_ref_receiver;

use cgp_macro_core::types::attributes::check_dyn_component;
use proc_macro2::TokenStream;
use syn::ItemTrait;

/// Whether `check_dyn_component` accepts the consumer trait `tokens`.
pub fn accepts(tokens: TokenStream) -> bool {
    let consumer_trait: ItemTrait = syn::parse2(tokens.clone())
        .unwrap_or_else(|error| panic!("parsing `{tokens}` failed: {error}"));

    check_dyn_component(&consumer_trait).is_ok()
}
