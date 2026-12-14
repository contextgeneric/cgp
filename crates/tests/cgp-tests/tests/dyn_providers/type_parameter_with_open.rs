//! A component with a type parameter gets one dyn-compatible trait over that parameter, and `open`
//! wires each value of the parameter to its own field.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use cgp::core::component::{AsDyn, UseDyn};
use cgp::prelude::*;

pub struct Usd;
pub struct Eur;

#[cgp_component(PriceFormatter)]
#[derive_dyn]
pub trait CanFormatPrice<Currency> {
    fn format_price(&self, cents: u64) -> String;
}

#[cgp_impl(new FormatDollars)]
impl PriceFormatter<Usd> {
    fn format_price(&self, cents: u64) -> String {
        format!("${}.{:02}", cents / 100, cents % 100)
    }
}

#[cgp_impl(new FormatEuros)]
impl PriceFormatter<Eur> {
    fn format_price(&self, cents: u64) -> String {
        format!("{},{:02} €", cents / 100, cents % 100)
    }
}

#[derive(HasField)]
pub struct Shop {
    pub usd_formatter: Box<dyn DynPriceFormatter<Shop, Usd>>,
    pub eur_formatter: Box<dyn DynPriceFormatter<Shop, Eur>>,
}

delegate_components! {
    Shop {
        open PriceFormatterComponent;

        @PriceFormatterComponent.Usd: UseDyn<Symbol!("usd_formatter")>,
        @PriceFormatterComponent.Eur: UseDyn<Symbol!("eur_formatter")>,
    }
}

check_components! {
    Shop {
        PriceFormatterComponent: [Usd, Eur],
    }
}

// Property: for all type arguments T that `open` wires to `UseDyn<Tag_T>`, a call
//   `CanFormatPrice::<T>::format_price(c, x)` reaches the value in field `Tag_T`.
// Inputs: two currencies wired to two fields, each holding the provider for its own currency, and
//   one amount whose two formats differ.
#[test]
fn each_type_argument_reaches_its_own_field() {
    let shop = Shop {
        usd_formatter: Box::new(AsDyn::<FormatDollars>::new()),
        eur_formatter: Box::new(AsDyn::<FormatEuros>::new()),
    };

    assert_eq!(CanFormatPrice::<Usd>::format_price(&shop, 1250), "$12.50");
    assert_eq!(CanFormatPrice::<Eur>::format_price(&shop, 1250), "12,50 €");
}
