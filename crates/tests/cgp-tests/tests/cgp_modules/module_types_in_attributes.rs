//! A module type has its bare name in every attribute of its module, as it has in the module's
//! functions.
//!
//! Each module below names a type of its own in one attribute, and its test calls a function that
//! needs what the attribute says.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use core::marker::PhantomData;

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
};
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder, HasField, ValueGetter};
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency: PartialEq;
}

#[cgp_component(Describer)]
pub trait CanDescribe<Value> {
    fn describe(&self, value: Value) -> String;
}

#[derive(HasField)]
pub struct App {
    pub raw_bill: RawBill,
}

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
        ErrorTypeProviderComponent: UseType<AppError>,
        OutcomeTypeProviderComponent: UseType<refusals_types::Refusal<String>>,
        [ErrorRaiserComponent, ErrorRaiserWithContextComponent]: RaiseFrom,
        DescriberComponent: DescribeRefund,
    }
}

fn app() -> App {
    App {
        raw_bill: RawBill("EUR"),
    }
}

// `#[handle_error]`

#[derive(Debug, PartialEq)]
pub struct AppError(pub String);

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
#[handle_error(Unpaid)]
pub mod payments {
    use super::HasCurrencyType;

    pub struct Unpaid {
        pub currency: Currency,
    }

    pub fn refuse_payment(&self, currency: Currency) -> Result<(), Error> {
        Err(Unpaid { currency }).raise_error()
    }
}

impl From<payments_types::Unpaid<String>> for AppError {
    fn from(error: payments_types::Unpaid<String>) -> Self {
        Self(error.currency)
    }
}

// Property: for every module type `T` that `#[handle_error(T)]` lists, an untyped `.raise_error()`
//   raises a `T` through the context.
#[test]
fn a_listed_source_error_is_a_module_type() {
    assert_eq!(
        app().refuse_payment("EUR".to_owned()),
        Err(AppError("EUR".to_owned()))
    );
}

// An equality in `#[use_type]`

#[cgp_type]
pub trait HasOutcomeType {
    type Outcome;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency, HasOutcomeType.{Outcome = Refusal})]
pub mod refusals {
    use super::{HasCurrencyType, HasOutcomeType};

    pub struct Refusal {
        pub currency: Currency,
    }

    pub fn refuse(currency: Currency) -> Outcome {
        Refusal { currency }
    }
}

// Property: for every module type `T`, `{Outcome = T}` makes the imported type and `T` one type in
//   the module's functions.
#[test]
fn an_import_equals_a_module_type() {
    let refusal: Refusal<App> = App::refuse("EUR".to_owned());
    assert_eq!(refusal.currency, "EUR");
}

// The argument of an import's trait

pub trait CanIssueReceipt<Sold> {
    type Receipt;

    fn issue_receipt(sold: Sold) -> Self::Receipt;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency, CanIssueReceipt<Sale>.Receipt)]
pub mod sales {
    use super::{CanIssueReceipt, HasCurrencyType};

    pub struct Sale {
        pub currency: Currency,
    }

    pub fn new_sale(currency: Currency) -> Sale {
        Sale { currency }
    }

    pub fn sell(currency: Currency) -> Receipt {
        Self::issue_receipt(Sale { currency })
    }
}

#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Sales.Sale, CanIssueReceipt<Sale>.Receipt)]
pub fn sell_twice(&self, first: Currency, second: Currency) -> [Receipt; 2] {
    let second = Self::new_sale(second);
    [Self::sell(first), Self::issue_receipt(second)]
}

impl CanIssueReceipt<Sale<App>> for App {
    type Receipt = String;

    fn issue_receipt(sold: Sale<App>) -> String {
        sold.currency
    }
}

// Concern: with `Sale<Self>` on the module's trait, a consumer that does not open `Sale` has
//   another `Receipt` than the module's functions.
// Handled: the trait names the projection, as `CanIssueReceipt<Self::Sale>`.
// Property: for every module type `T`, an import from `Trait<T>` is one type in the module's
//   functions and in a consumer that imports `T` plainly.
#[test]
fn an_import_takes_a_module_type_as_its_argument() {
    assert_eq!(
        app().sell_twice("EUR".to_owned(), "USD".to_owned()),
        ["EUR", "USD"]
    );
}

// The context of an import

pub trait HasLabel {
    type Label;

    fn label(self) -> Self::Label;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency, HasLabel.Label in Coin)]
pub mod coins {
    use super::{HasCurrencyType, HasLabel};

    pub struct Coin {
        pub currency: Currency,
    }

    pub fn label_of(coin: Coin) -> Label {
        coin.label()
    }
}

impl<Currency> HasLabel for coins_types::Coin<Currency> {
    type Label = Currency;

    fn label(self) -> Currency {
        self.currency
    }
}

// Property: for every module type `T`, an import `in T` projects on the context's `T`.
#[test]
fn an_import_takes_a_module_type_as_its_context() {
    let coin: Coin<App> = coins_types::Coin {
        currency: "EUR".to_owned(),
    };
    assert_eq!(App::label_of(coin), "EUR");
}

// `#[use_provider]`, in a bound and as the provider, beside `#[generics]`, whose parameter the
// completed name takes too

pub struct Labelled<Value>(PhantomData<Value>);

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
#[generics(Inner)]
#[use_provider(Inner: Describer<Order>, Labelled<Order>: Describer<u8>)]
pub mod orders {
    use core::marker::PhantomData;

    use super::{Describer, HasCurrencyType, Labelled};

    pub struct Order {
        pub currency: Currency,
        pub inner: PhantomData<Inner>,
    }

    pub fn describe_order(&self, currency: Currency) -> String {
        Inner::describe(
            self,
            Order {
                currency,
                inner: PhantomData,
            },
        )
    }

    pub fn describe_count(&self, count: u8) -> String {
        Labelled::<Order>::describe(self, count)
    }
}

#[cgp_impl(new DescribeOrder)]
impl<Inner> Describer<orders_types::Order<String, Inner>> {
    fn describe(&self, value: orders_types::Order<String, Inner>) -> String {
        value.currency
    }
}

#[cgp_impl(Labelled<orders_types::Order<String, Inner>>)]
impl<Inner> Describer<u8> {
    fn describe(&self, value: u8) -> String {
        format!("{value} orders")
    }
}

// Property: for every module type `T`, a provider bound on `T`, and a provider that takes `T`,
//   serve the context's `T`, with every parameter of `#[generics]`.
#[test]
fn an_inner_provider_takes_a_module_type() {
    let app = app();
    let description = <App as Orders<DescribeOrder>>::describe_order(&app, "EUR".to_owned());
    assert_eq!(description, "EUR");
    let count = <App as Orders<DescribeOrder>>::describe_count(&app, 2);
    assert_eq!(count, "2 orders");
}

// `#[impl_generics]`

#[derive(Clone)]
pub struct RawBill(pub &'static str);

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
#[impl_generics(Raw: Clone + Into<Bill>)]
pub mod bills {
    use super::HasCurrencyType;

    pub struct Bill {
        pub currency: Currency,
    }

    pub fn read_bill(&self, #[implicit] raw_bill: &Raw) -> Bill {
        raw_bill.clone().into()
    }
}

impl From<RawBill> for bills_types::Bill<String> {
    fn from(raw: RawBill) -> Self {
        Self {
            currency: raw.0.to_owned(),
        }
    }
}

// Property: for every module type `T`, a bound of an impl's parameter on `T` gives the functions
//   the context's `T`.
#[test]
fn an_impl_parameter_is_bounded_by_a_module_type() {
    let bill: Bill<App> = app().read_bill();
    assert_eq!(bill.currency, "EUR");
}

// `#[generics]`

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
#[generics(Source: Into<Fee>)]
pub mod fees {
    use core::marker::PhantomData;

    use super::HasCurrencyType;

    pub struct Fee {
        pub currency: Currency,
        pub source: PhantomData<Source>,
    }

    pub fn fee_of(source: Source) -> Fee {
        source.into()
    }
}

impl From<&'static str> for fees_types::Fee<String, &'static str> {
    fn from(currency: &'static str) -> Self {
        Self {
            currency: currency.to_owned(),
            source: PhantomData,
        }
    }
}

/// Calls the module for any context, with the bound stated over the opaque type.
pub fn generic_fee<Context, Source>(source: Source) -> Context::Fee
where
    Context: Fees<Source>,
    Source: Into<<Context as Fees<Source>>::Fee>,
{
    Context::fee_of(source)
}

// Property: for every module type `T`, a bound of a module's parameter on `T` holds for a generic
//   caller that states it over the trait's `T`, and gives the functions the context's `T`.
#[test]
fn a_module_parameter_is_bounded_by_a_module_type() {
    assert_eq!(generic_fee::<App, _>("EUR").currency, "EUR");
}

// `#[bounds]`

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod prices {
    use super::HasCurrencyType;

    pub struct Quote {
        pub currency: Currency,
    }

    #[bounds(PartialEq<Quote>)]
    pub struct Price {
        pub currency: Currency,
    }

    pub fn new_quote(currency: Currency) -> Quote {
        Quote { currency }
    }

    pub fn new_price(currency: Currency) -> Price {
        Price { currency }
    }
}

impl<Currency: PartialEq> PartialEq<prices_types::Quote<Currency>>
    for prices_types::Price<Currency>
{
    fn eq(&self, quote: &prices_types::Quote<Currency>) -> bool {
        self.currency == quote.currency
    }
}

#[cgp_fn]
#[use_type(Prices.{Price, Quote})]
pub fn meets_quote(&self, price: &Price, quote: &Quote) -> bool {
    price == quote
}

// Concern: the trait could state the bound on the alias, as `PartialEq<Quote<Self>>`, which a
//   consumer cannot tell to be its opaque `Quote`.
// Handled: on the trait, the type in the bound is the projection, as `PartialEq<Self::Quote>`.
// Property: for all module types `T` and `U` with `#[bounds(PartialEq<U>)]` on `T`, a consumer that
//   imports both without opening them can compare them.
#[test]
fn a_bound_on_a_module_type_reaches_a_consumer() {
    let price = App::new_price("EUR".to_owned());

    assert!(app().meets_quote(&price, &App::new_quote("EUR".to_owned())));
    assert!(!app().meets_quote(&price, &App::new_quote("USD".to_owned())));
}

// The bound of a type's own parameter

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod rates {
    use super::HasCurrencyType;

    pub struct Rate {
        pub currency: Currency,
    }

    pub struct Pending<Source: Into<Rate>> {
        pub source: Source,
        pub previous: Currency,
    }

    pub fn suspend<Source: Into<Rate>>(source: Source, previous: Currency) -> Pending<Source> {
        Pending { source, previous }
    }

    pub fn resolve<Source: Into<Rate>>(pending: Pending<Source>) -> Rate {
        pending.source.into()
    }
}

impl From<&'static str> for rates_types::Rate<String> {
    fn from(currency: &'static str) -> Self {
        Self {
            currency: currency.to_owned(),
        }
    }
}

// Property: for all module types `T` and `U<V: Into<T>>`, a function of the module with the same
//   bound on its own parameter can take and return a `U<V>`.
#[test]
fn a_type_parameter_is_bounded_by_a_module_type() {
    let pending: Pending<App, &'static str> = App::suspend("EUR", "USD".to_owned());
    assert_eq!(pending.previous, "USD");
    assert_eq!(App::resolve(pending).currency, "EUR");
}

// The getter of `#[implicit]`

pub struct ReadAs<Value>(PhantomData<Value>);

impl<Context, Tag, Value> ValueGetter<Context, Tag> for ReadAs<Value>
where
    Context: HasField<Tag, Value: Clone + Into<Value>>,
{
    type Value = Value;

    fn get_value(context: &Context, tag: PhantomData<Tag>) -> Value {
        context.get_field(tag).clone().into()
    }
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod tolls {
    use super::{HasCurrencyType, ReadAs};

    pub struct Toll {
        pub currency: Currency,
    }

    pub fn read_toll(&self, #[implicit(ReadAs<Toll>)] raw_bill: Toll) -> Toll {
        raw_bill
    }
}

impl From<RawBill> for tolls_types::Toll<String> {
    fn from(raw: RawBill) -> Self {
        Self {
            currency: raw.0.to_owned(),
        }
    }
}

// Property: for every module type `T`, a getter `G<T>` reads the field for the context's `T`.
#[test]
fn a_getter_takes_a_module_type() {
    let toll: Toll<App> = app().read_toll();
    assert_eq!(toll.currency, "EUR");
}

// An import's argument and the bound of a `#[generics]` parameter, in a builder step

#[derive(CgpData)]
pub struct Shop {
    pub currency: String,
    pub receipt: String,
}

delegate_components! {
    Shop {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

impl<Context, Source> CanIssueReceipt<tickets_types::Ticket<String, Source>> for Context {
    type Receipt = String;

    fn issue_receipt(sold: tickets_types::Ticket<String, Source>) -> String {
        sold.currency
    }
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency, CanIssueReceipt<Ticket>.Receipt)]
#[generics(Source: Into<Ticket>)]
pub mod tickets {
    use core::marker::PhantomData;

    use super::{CanIssueReceipt, HasCurrencyType};

    pub struct Ticket {
        pub currency: Currency,
        pub source: PhantomData<Source>,
    }

    #[builder(receipt => build_receipt)]
    pub fn renew(&self, source: Source, previous: Receipt) -> Receipt {
        drop(previous);
        Self::issue_receipt(source.into())
    }
}

impl From<&'static str> for tickets_types::Ticket<String, &'static str> {
    fn from(currency: &'static str) -> Self {
        Self {
            currency: currency.to_owned(),
            source: PhantomData,
        }
    }
}

// Property: for every module type `T`, an import from `Trait<T>` and a parameter bounded by `T` are
//   in a builder step what they are in its function.
// Relies on: the step that inserts a function's value, which the `builder_functions` target tests.
#[test]
fn a_step_takes_what_its_function_names_over_a_module_type() {
    let shop = Shop::builder()
        .build_field(PhantomData::<Symbol!("currency")>, "GBP".to_owned())
        .build_receipt("EUR", "USD".to_owned())
        .finalize_build();

    assert_eq!(shop.receipt, "EUR");
}

// `#[uses]`, `#[extend]`, and `#[extend_where]`

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
#[generics(Source)]
#[uses(CanDescribe<Refund>)]
#[extend(CanIssueReceipt<Refund>)]
#[extend_where(Source: Into<Refund>)]
pub mod refunds {
    use core::marker::PhantomData;

    use super::{CanDescribe, CanIssueReceipt, HasCurrencyType};

    pub struct Refund {
        pub currency: Currency,
        pub source: PhantomData<Source>,
    }

    pub fn describe_refund(&self, source: Source) -> String {
        self.describe(source.into())
    }
}

impl<Source> CanIssueReceipt<Refund<App, Source>> for App {
    type Receipt = String;

    fn issue_receipt(sold: Refund<App, Source>) -> String {
        sold.currency
    }
}

#[cgp_impl(new DescribeRefund)]
impl<Source> Describer<refunds_types::Refund<String, Source>> {
    fn describe(&self, value: refunds_types::Refund<String, Source>) -> String {
        format!("refund in {}", value.currency)
    }
}

impl From<&'static str> for refunds_types::Refund<String, &'static str> {
    fn from(currency: &'static str) -> Self {
        Self {
            currency: currency.to_owned(),
            source: PhantomData,
        }
    }
}

/// Issues a receipt for the opaque type, through the module's supertrait.
pub fn receipt_of_refund<Context, Source>(
    source: Source,
) -> <Context as CanIssueReceipt<<Context as Refunds<Source>>::Refund>>::Receipt
where
    Context: Refunds<Source>,
    Source: Into<<Context as Refunds<Source>>::Refund>,
{
    Context::issue_receipt(source.into())
}

// Property: for every module type `T`, a function calls a trait that `#[uses]` takes over `T`. A
//   generic caller has the supertrait of `#[extend]` over the trait's `T`, and meets the predicate
//   of `#[extend_where]` with a bound over it.
#[test]
fn a_dependency_a_supertrait_and_a_predicate_name_a_module_type() {
    assert_eq!(app().describe_refund("EUR"), "refund in EUR");
    assert_eq!(receipt_of_refund::<App, _>("EUR"), "EUR");
}
