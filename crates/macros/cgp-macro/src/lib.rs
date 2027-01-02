#![doc = include_str!("../README.md")]
#![no_std]
#![warn(missing_docs)]

use proc_macro::TokenStream;

/// Turn a trait into a CGP component, whose implementation each context chooses by its wiring.
///
/// Callers use the trait as it is written, which makes it the *consumer trait*. The macro adds a
/// *provider trait*, which any number of types can implement for the same context, and a key that
/// stands for the component in a wiring table. The argument names the provider trait, and the key
/// has that name with `Component` after it.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[cgp_component(Greeter)]
/// pub trait CanGreet {
///     fn greet(&self) -> String;
/// }
///
/// #[cgp_impl(new GreetHello)]
/// impl Greeter {
///     fn greet(&self, #[implicit] name: &str) -> String {
///         format!("Hello, {name}!")
///     }
/// }
///
/// #[derive(HasField)]
/// pub struct Person {
///     pub name: String,
/// }
///
/// delegate_components! {
///     Person {
///         GreeterComponent: GreetHello,
///     }
/// }
///
/// let person = Person { name: "Ada".to_owned() };
/// assert_eq!(person.greet(), "Hello, Ada!");
/// ```
///
/// The argument also has a longer form, in which `name` and `context` may be left out:
/// `#[cgp_component { name: GreeterComponent, provider: Greeter, context: __Context__ }]`.
///
/// [`#[cgp_type]`](macro@cgp_type) defines a component for an abstract type, and
/// [`#[cgp_getter]`](macro@cgp_getter) one for a getter.
///
/// The trait can carry further attributes: [`#[extend]`][extend] and [`#[use_type]`][use_type] for
/// its supertraits, [`#[prefix]`][prefix] for a path in a namespace, [`#[derive_dyn]`][derive_dyn]
/// for a provider chosen at runtime, [`#[derive_dispatch]`][derive_dispatch] for an enum, and
/// [`#[derive_dyn_dispatch]`][derive_dyn_dispatch] for a value behind a trait object. See the
/// [reference] for the generated code.
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/cgp_component
/// [extend]: https://contextgeneric.dev/docs/reference/attributes/extend
/// [use_type]: https://contextgeneric.dev/docs/reference/attributes/use_type
/// [prefix]: https://contextgeneric.dev/docs/reference/attributes/prefix
/// [derive_dyn]: https://contextgeneric.dev/docs/reference/attributes/derive_dyn
/// [derive_dispatch]: https://contextgeneric.dev/docs/reference/attributes/derive_dispatch
/// [derive_dyn_dispatch]: https://contextgeneric.dev/docs/reference/attributes/derive_dyn_dispatch
#[proc_macro_attribute]
pub fn cgp_component(attr: TokenStream, item: TokenStream) -> TokenStream {
    cgp_macro_lib::cgp_component(attr.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implement a provider trait for a provider struct that exists, in the form that the other
/// provider macros expand to.
///
/// The impl names the context as the first parameter of the provider trait, and its methods take
/// the context as an argument. The macro adds an impl of `IsProviderFor` with the same `where`
/// clause, from which the compiler names a missing dependency when a context uses the provider.
/// Prefer [`#[cgp_impl]`](macro@cgp_impl), which writes the same provider with `self`.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[cgp_component(Greeter)]
/// pub trait CanGreet {
///     fn greet(&self) -> String;
/// }
///
/// #[cgp_auto_getter]
/// pub trait HasName {
///     fn name(&self) -> &str;
/// }
///
/// pub struct GreetHello;
///
/// #[cgp_provider]
/// impl<Context> Greeter<Context> for GreetHello
/// where
///     Context: HasName,
/// {
///     fn greet(context: &Context) -> String {
///         format!("Hello, {}!", context.name())
///     }
/// }
/// ```
///
/// The macro takes the component's key from the name of the provider trait, here
/// `GreeterComponent`, which has to be in scope. The argument names another key, as in
/// `#[cgp_provider(GreeterComponent)]`.
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/cgp_provider
#[proc_macro_attribute]
pub fn cgp_provider(attr: TokenStream, item: TokenStream) -> TokenStream {
    cgp_macro_lib::cgp_provider(attr.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Write a provider for a component as if it implemented the consumer trait, with `self` and
/// `Self`.
///
/// The argument names the provider, and `new` before the name also declares its struct. Inside the
/// impl, `self` and `Self` are the context that uses the provider, and not the provider itself. An
/// argument marked [`#[implicit]`][implicit] is read from the context's field of that name, and
/// [`#[uses(...)]`][uses] names the traits that the provider needs from the context.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[cgp_component(AreaCalculator)]
/// pub trait CanCalculateArea {
///     fn area(&self) -> f64;
/// }
///
/// #[cgp_impl(new RectangleArea)]
/// impl AreaCalculator {
///     fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
///         width * height
///     }
/// }
///
/// #[derive(HasField)]
/// pub struct Rectangle {
///     pub width: f64,
///     pub height: f64,
/// }
///
/// delegate_components! {
///     Rectangle {
///         AreaCalculatorComponent: RectangleArea,
///     }
/// }
///
/// let rectangle = Rectangle { width: 2.0, height: 3.0 };
/// assert_eq!(rectangle.area(), 6.0);
/// ```
///
/// The macro takes the component's key from the name of the provider trait, so a provider in
/// another module imports `AreaCalculatorComponent` beside `AreaCalculator`. With `Self` as the
/// argument, the macro implements the consumer trait directly for one context, as in
/// `#[cgp_impl(Self)] impl CanCalculateArea for Rectangle`.
///
/// The impl can carry further attributes: [`#[use_provider]`][use_provider] for an inner provider,
/// [`#[use_type]`][use_type] for an abstract type, [`#[handle_error]`][handle_error] and
/// [`#[handle_log]`][handle_log] for errors and logs, and [`#[default_impl]`][default_impl] for a
/// default in a namespace.
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/cgp_impl
/// [implicit]: https://contextgeneric.dev/docs/reference/attributes/implicit
/// [uses]: https://contextgeneric.dev/docs/reference/attributes/uses
/// [use_provider]: https://contextgeneric.dev/docs/reference/attributes/use_provider
/// [use_type]: https://contextgeneric.dev/docs/reference/attributes/use_type
/// [handle_error]: https://contextgeneric.dev/docs/reference/attributes/handle_error
/// [handle_log]: https://contextgeneric.dev/docs/reference/attributes/handle_log
/// [default_impl]: https://contextgeneric.dev/docs/reference/attributes/default_impl
#[proc_macro_attribute]
pub fn cgp_impl(attr: TokenStream, item: TokenStream) -> TokenStream {
    cgp_macro_lib::cgp_impl(attr.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Turn a function that calls builder steps into a composite builder step.
///
/// A builder step is a function that adds a field to a record under construction, as
/// [`#[cgp_fn]`](macro@cgp_fn) makes one with `#[builder(field => method)]`.
/// [`#[use_builder(...)]`][use_builder] declares the steps that the composite chains, and
/// [`#[finalize]`][finalize] also finishes the build.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[cgp_fn]
/// #[builder(port => init_port)]
/// pub fn choose_port(offset: u16) -> u16 {
///     8000 + offset
/// }
///
/// #[cgp_fn]
/// #[builder(address => build_address)]
/// pub fn format_address(&self, #[implicit] port: u16) -> String {
///     format!("localhost:{port}")
/// }
///
/// #[cgp_builder]
/// #[finalize]
/// #[use_builder(InitPort, BuildAddress)]
/// pub fn load_app(offset: u16) -> Self {
///     Self::init_port(offset).build_address()
/// }
///
/// #[derive(CgpData)]
/// pub struct App {
///     pub port: u16,
///     pub address: String,
/// }
///
/// let app = App::load_app(80);
/// assert_eq!(app.address, "localhost:8080");
/// ```
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/cgp_builder
/// [use_builder]: https://contextgeneric.dev/docs/reference/attributes/use_builder
/// [finalize]: https://contextgeneric.dev/docs/reference/attributes/finalize
#[proc_macro_attribute]
pub fn cgp_builder(attr: TokenStream, item: TokenStream) -> TokenStream {
    cgp_macro_lib::cgp_builder(attr.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Turn a function into a method of every context that has what the function needs.
///
/// The macro generates a trait with the function as its method, and one blanket impl. The trait
/// has the function's name in PascalCase, unless the argument names it, as in
/// `#[cgp_fn(CanCalculateArea)]`. An argument marked [`#[implicit]`][implicit] is read from the
/// context's field of that name, and leaves the method's signature.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[cgp_fn]
/// pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
///     width * height
/// }
///
/// #[derive(HasField)]
/// pub struct Rectangle {
///     pub width: f64,
///     pub height: f64,
/// }
///
/// let rectangle = Rectangle { width: 2.0, height: 3.0 };
/// assert_eq!(rectangle.rectangle_area(), 6.0);
/// ```
///
/// The function has this one implementation. Where contexts choose among several, define a
/// component with [`#[cgp_component]`](macro@cgp_component). With `#[builder(field => method)]`,
/// the function also becomes a
/// [builder step](https://contextgeneric.dev/docs/reference/attributes/builder).
///
/// The default name can hide a trait of Rust's prelude: a function `send` gives a trait `Send`.
/// Name the trait in such a case.
///
/// The function can carry further attributes: [`#[uses]`][uses] and
/// [`#[use_provider]`][use_provider] for what it needs, [`#[use_type]`][use_type] for an abstract
/// type, [`#[handle_error]`][handle_error] and [`#[handle_log]`][handle_log] for errors and logs,
/// and [`#[extend]`][extend], [`#[extend_where]`][extend_where], and
/// [`#[impl_generics]`][impl_generics] for the generated trait and impl.
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/cgp_fn
/// [implicit]: https://contextgeneric.dev/docs/reference/attributes/implicit
/// [uses]: https://contextgeneric.dev/docs/reference/attributes/uses
/// [use_provider]: https://contextgeneric.dev/docs/reference/attributes/use_provider
/// [use_type]: https://contextgeneric.dev/docs/reference/attributes/use_type
/// [handle_error]: https://contextgeneric.dev/docs/reference/attributes/handle_error
/// [handle_log]: https://contextgeneric.dev/docs/reference/attributes/handle_log
/// [extend]: https://contextgeneric.dev/docs/reference/attributes/extend
/// [extend_where]: https://contextgeneric.dev/docs/reference/attributes/extend_where
/// [impl_generics]: https://contextgeneric.dev/docs/reference/attributes/impl_generics
#[proc_macro_attribute]
pub fn cgp_fn(attr: TokenStream, item: TokenStream) -> TokenStream {
    cgp_macro_lib::cgp_fn(attr.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Turn an inline module into one trait, whose methods are the module's public functions and whose
/// associated types are its public types.
///
/// The trait has the module's name in PascalCase, unless the argument names it, and one blanket
/// impl. The types of the module can hold the abstract types of the context, which
/// `#[use_type(...)]` imports. Outside the module, `Amount<App>` is the type `Amount` for the
/// context `App`.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[cgp_type]
/// pub trait HasQuantityType {
///     type Quantity: PartialOrd;
/// }
///
/// #[cgp_module]
/// #[use_type(HasQuantityType.Quantity)]
/// pub mod orders {
///     use super::HasQuantityType;
///
///     pub struct Amount {
///         pub quantity: Quantity,
///     }
///
///     pub fn new_amount(quantity: Quantity) -> Amount {
///         Amount { quantity }
///     }
///
///     pub fn within_limit(&self, #[implicit] limit: &Quantity, amount: &Amount) -> bool {
///         amount.quantity <= *limit
///     }
/// }
///
/// #[derive(HasField)]
/// pub struct App {
///     pub limit: u32,
/// }
///
/// delegate_components! {
///     App {
///         QuantityTypeProviderComponent: UseType<u32>,
///     }
/// }
///
/// fn main() {
///     let app = App { limit: 10 };
///     let amount: Amount<App> = App::new_amount(5);
///     assert!(app.within_limit(&amount));
/// }
/// ```
///
/// A type that holds an abstract type stands in an inner module, which an impl by hand names, as
/// `orders_types::Amount<Quantity>` here. With `#[builder(field => method)]`, a public function
/// also becomes a [builder step](https://contextgeneric.dev/docs/reference/attributes/builder).
///
/// The module takes the attributes of [`#[cgp_fn]`](macro@cgp_fn), and [`#[generics]`][generics]
/// for a parameter of every item. In the module, [`#[bounds]`][bounds] promises a trait on one of
/// its types. Code outside opens such a type with [`#[use_type]` and `open`][use_type_open].
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/cgp_module
/// [generics]: https://contextgeneric.dev/docs/reference/attributes/generics
/// [bounds]: https://contextgeneric.dev/docs/reference/attributes/bounds
/// [use_type_open]: https://contextgeneric.dev/docs/reference/attributes/use_type_open
#[proc_macro_attribute]
pub fn cgp_module(attr: TokenStream, item: TokenStream) -> TokenStream {
    cgp_macro_lib::cgp_module(attr.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implement a provider trait as [`#[cgp_provider]`](macro@cgp_provider) does, and declare the
/// provider struct too.
///
/// The struct is public. Prefer [`#[cgp_impl(new ...)]`](macro@cgp_impl), which writes the same
/// provider with `self`.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[cgp_component(Greeter)]
/// pub trait CanGreet {
///     fn greet(&self) -> String;
/// }
///
/// // Declares `pub struct GreetHello;` beside the impl.
/// #[cgp_new_provider]
/// impl<Context> Greeter<Context> for GreetHello {
///     fn greet(_context: &Context) -> String {
///         "Hello!".to_owned()
///     }
/// }
/// ```
///
/// See the [reference], which covers both macros.
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/cgp_provider
#[proc_macro_attribute]
pub fn cgp_new_provider(attr: TokenStream, item: TokenStream) -> TokenStream {
    cgp_macro_lib::cgp_new_provider(attr.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Define a getter as a component, so that a context's wiring chooses the field that it reads.
///
/// The provider trait of `HasName` is called `NameGetter`, unless the argument names it. The
/// provider `UseField` reads the field that its tag names. Most getters read a field of their own
/// name, for which [`#[cgp_auto_getter]`](macro@cgp_auto_getter) or an `#[implicit]` argument
/// needs no wiring.
///
/// # Example
///
/// ```rust
/// use cgp::core::field::impls::UseField;
/// use cgp::prelude::*;
///
/// #[cgp_getter]
/// pub trait HasName {
///     fn name(&self) -> &str;
/// }
///
/// #[derive(HasField)]
/// pub struct Person {
///     pub first_name: String,
/// }
///
/// delegate_components! {
///     Person {
///         NameGetterComponent: UseField<Symbol!("first_name")>,
///     }
/// }
///
/// let person = Person { first_name: "Ada".to_owned() };
/// assert_eq!(person.name(), "Ada");
/// ```
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/cgp_getter
#[proc_macro_attribute]
pub fn cgp_getter(attr: TokenStream, item: TokenStream) -> TokenStream {
    cgp_macro_lib::cgp_getter(attr.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implement a getter trait for every context that has a field with the name of each method.
///
/// The return type decides how the field is read: `&str` borrows a `String`, `&T` borrows a `T`,
/// and an owned type copies the field. A provider that only reads a field of its own context needs
/// no trait for it, since an `#[implicit]` argument reads the field too.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[cgp_auto_getter]
/// pub trait HasName {
///     fn name(&self) -> &str;
/// }
///
/// #[derive(HasField)]
/// pub struct Person {
///     pub name: String,
/// }
///
/// let person = Person { name: "Ada".to_owned() };
/// assert_eq!(person.name(), "Ada");
/// ```
///
/// [`#[cgp_getter]`](macro@cgp_getter) lets each context choose the field instead. See the
/// [reference] for the forms of the return type.
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/cgp_auto_getter
#[proc_macro_attribute]
pub fn cgp_auto_getter(attr: TokenStream, item: TokenStream) -> TokenStream {
    cgp_macro_lib::cgp_auto_getter(attr.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Wire a context: name the provider that implements each of its components.
///
/// Each entry maps the key of a component to a provider. The compiler looks the provider up when
/// it checks a call, so the table itself costs nothing at run time. An entry is not checked by
/// itself, so add a [`check_components!`](macro@check_components) for the context.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[cgp_component(Greeter)]
/// pub trait CanGreet {
///     fn greet(&self) -> String;
/// }
///
/// #[cgp_impl(new GreetHello)]
/// impl Greeter {
///     fn greet(&self, #[implicit] name: &str) -> String {
///         format!("Hello, {name}!")
///     }
/// }
///
/// #[cgp_impl(new GreetBriefly)]
/// impl Greeter {
///     fn greet(&self) -> String {
///         "Hi!".to_owned()
///     }
/// }
///
/// #[derive(HasField)]
/// pub struct Person {
///     pub name: String,
/// }
///
/// pub struct Robot;
///
/// delegate_components! {
///     Person {
///         GreeterComponent: GreetHello,
///     }
/// }
///
/// delegate_components! {
///     Robot {
///         GreeterComponent: GreetBriefly,
///     }
/// }
///
/// let person = Person { name: "Ada".to_owned() };
/// assert_eq!(person.greet(), "Hello, Ada!");
/// assert_eq!(Robot.greet(), "Hi!");
/// ```
///
/// A table can also take these forms:
///
/// - `type Error = AppError;` at the start of the table binds an abstract type, by the short name
///   that [`#[cgp_type]`](macro@cgp_type) gives its key.
/// - `[FirstComponent, SecondComponent]: Provider` gives several components one provider.
/// - `new MyComponents { ... }` declares the struct `MyComponents` too, for a table that contexts
///   use as a provider.
/// - `open AreaCalculatorComponent;` at the start of the table lets entries such as
///   `@AreaCalculatorComponent.Circle: CircleArea` choose a provider for each type.
/// - `namespace DefaultNamespace;` at the start joins a namespace, as
///   [`cgp_namespace!`](macro@cgp_namespace) defines one.
///
/// See the [reference] for every form.
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/delegate_components
#[proc_macro]
pub fn delegate_components(body: TokenStream) -> TokenStream {
    cgp_macro_lib::delegate_components(body.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Define a namespace: a wiring table that several contexts can join.
///
/// A context joins it with a `namespace` statement in
/// [`delegate_components!`](macro@delegate_components), and then has the namespace's entries
/// beside its own. It cannot replace an entry of the namespace, so a namespace holds what its
/// contexts share. A namespace can take the entries of another one, as in
/// `new AppNamespace: DefaultNamespace { ... }`.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[cgp_component(Greeter)]
/// pub trait CanGreet {
///     fn greet(&self) -> String;
/// }
///
/// #[cgp_impl(new GreetHello)]
/// impl Greeter {
///     fn greet(&self, #[implicit] name: &str) -> String {
///         format!("Hello, {name}!")
///     }
/// }
///
/// cgp_namespace! {
///     new AppNamespace {
///         GreeterComponent: GreetHello,
///     }
/// }
///
/// #[derive(HasField)]
/// pub struct Person {
///     pub name: String,
/// }
///
/// delegate_components! {
///     Person {
///         namespace AppNamespace;
///     }
/// }
///
/// let person = Person { name: "Ada".to_owned() };
/// assert_eq!(person.greet(), "Hello, Ada!");
/// ```
///
/// See the [reference] for entries that lead to a path, which each context wires by itself.
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/cgp_namespace
#[proc_macro]
pub fn cgp_namespace(body: TokenStream) -> TokenStream {
    cgp_macro_lib::cgp_namespace(body.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Check at compile time that a context can use the components that it wires.
///
/// [`delegate_components!`](macro@delegate_components) accepts an entry whose provider needs
/// something that the context lacks, and the error comes at the first use. A check reports it at
/// once, and names what is missing.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[cgp_component(Greeter)]
/// pub trait CanGreet {
///     fn greet(&self) -> String;
/// }
///
/// #[cgp_impl(new GreetHello)]
/// impl Greeter {
///     fn greet(&self, #[implicit] name: &str) -> String {
///         format!("Hello, {name}!")
///     }
/// }
///
/// #[derive(HasField)]
/// pub struct Person {
///     pub name: String,
/// }
///
/// delegate_components! {
///     Person {
///         GreeterComponent: GreetHello,
///     }
/// }
///
/// // Without the field `name`, `Person` would fail here.
/// check_components! {
///     Person {
///         GreeterComponent,
///     }
/// }
/// ```
///
/// A component with type parameters takes the types to check after a colon, as
/// `AreaCalculatorComponent: Rectangle`, or as a tuple for several parameters. The macro generates
/// a trait `__CheckPerson`. A second check of `Person` in the module needs a name of its own, by
/// `#[check_trait(CheckPersonAgain)]` above `Person`.
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/check_components
#[proc_macro]
pub fn check_components(body: TokenStream) -> TokenStream {
    cgp_macro_lib::check_components(body.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Wire a context as [`delegate_components!`](macro@delegate_components) does, and check each
/// entry as [`check_components!`](macro@check_components) does.
///
/// The macro suits a first context and simple tables. It checks only `type` statements and the
/// entries that give a component a provider, so paths, redirects, `open` statements, and namespaces
/// stay unchecked. Write the two macros apart for those, and for a table that contexts use as a
/// provider.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[cgp_component(Greeter)]
/// pub trait CanGreet {
///     fn greet(&self) -> String;
/// }
///
/// #[cgp_impl(new GreetHello)]
/// impl Greeter {
///     fn greet(&self, #[implicit] name: &str) -> String {
///         format!("Hello, {name}!")
///     }
/// }
///
/// #[derive(HasField)]
/// pub struct Person {
///     pub name: String,
/// }
///
/// // Without the field `name`, `Person` would fail here.
/// delegate_and_check_components! {
///     Person {
///         GreeterComponent: GreetHello,
///     }
/// }
/// ```
///
/// `#[check_params(Rectangle)]` on an entry names the types to check for a component with type
/// parameters, and `#[skip_check]` leaves the entry's check out.
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/delegate_and_check_components
#[proc_macro]
pub fn delegate_and_check_components(body: TokenStream) -> TokenStream {
    cgp_macro_lib::delegate_and_check_components(body.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Define an abstract type: a component with one associated type, which each context chooses.
///
/// The trait has that type as its only item. The provider trait of `type Quantity` is called
/// `QuantityTypeProvider`, unless the argument names it, so the key is
/// `QuantityTypeProviderComponent`. The key also has the short name `Quantity`, in the module
/// `quantity_type_provider` that the macro writes. A context binds its own type to that name with a
/// `type` statement, and generic code imports the abstract type with
/// `#[use_type(HasQuantityType.Quantity)]`.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[cgp_type]
/// pub trait HasQuantityType {
///     type Quantity: Copy;
/// }
///
/// #[cgp_fn]
/// #[use_type(HasQuantityType.Quantity)]
/// pub fn stock_left(&self, #[implicit] stock: Quantity) -> Quantity {
///     stock
/// }
///
/// #[derive(HasField)]
/// pub struct Shop {
///     pub stock: u32,
/// }
///
/// delegate_components! {
///     Shop {
///         type quantity_type_provider::Quantity = u32;
///     }
/// }
///
/// assert_eq!(Shop { stock: 7 }.stock_left(), 7);
/// ```
///
/// The statement means the same as the entry `QuantityTypeProviderComponent: UseType<u32>`. A
/// module that only wires contexts can import `quantity_type_provider::Quantity`, and write
/// `type Quantity = u32;`.
///
/// A context can also implement the trait directly, as
/// `impl HasQuantityType for Shop { type Quantity = u32; }`.
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/cgp_type
#[proc_macro_attribute]
pub fn cgp_type(attrs: TokenStream, body: TokenStream) -> TokenStream {
    cgp_macro_lib::cgp_type(attrs.into(), body.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implement a trait for every type that has its supertraits, from the default definitions of its
/// items.
///
/// The trait then acts as an extension trait, or, without items, as an alias for its supertraits.
/// Each method and constant needs a default. The macro is not in `cgp::prelude`.
///
/// # Example
///
/// ```rust
/// use std::fmt::Display;
///
/// use cgp::core::macros::blanket_trait;
///
/// #[blanket_trait]
/// pub trait InBrackets: Display {
///     fn in_brackets(&self) -> String {
///         format!("[{self}]")
///     }
/// }
///
/// assert_eq!(42.in_brackets(), "[42]");
/// ```
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/blanket_trait
#[proc_macro_attribute]
pub fn blanket_trait(attr: TokenStream, item: TokenStream) -> TokenStream {
    cgp_macro_lib::blanket_trait(attr.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implement a trait for every extensible enum whose variants' payloads implement it.
///
/// The trait stays as it is written. The macro adds a blanket impl, in which each method finds the
/// variant that the value holds and calls the same method on its payload. So the trait needs no
/// component and no wiring.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[cgp_auto_dispatch]
/// pub trait HasArea {
///     fn area(&self) -> f64;
/// }
///
/// pub struct Square {
///     pub side: f64,
/// }
///
/// impl HasArea for Square {
///     fn area(&self) -> f64 {
///         self.side * self.side
///     }
/// }
///
/// pub struct Rectangle {
///     pub width: f64,
///     pub height: f64,
/// }
///
/// impl HasArea for Rectangle {
///     fn area(&self) -> f64 {
///         self.width * self.height
///     }
/// }
///
/// #[derive(CgpData)]
/// pub enum Shape {
///     Square(Square),
///     Rectangle(Rectangle),
/// }
///
/// let shape = Shape::Rectangle(Rectangle { width: 2.0, height: 3.0 });
/// assert_eq!(shape.area(), 6.0);
/// ```
///
/// The trait needs at least one method, and each method takes `self`, `&self`, or `&mut self`. An
/// associated type has to be the same for every payload.
///
/// See the [reference] for the signatures that the trait can have.
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/cgp_auto_dispatch
#[proc_macro_attribute]
pub fn cgp_auto_dispatch(attr: TokenStream, item: TokenStream) -> TokenStream {
    cgp_macro_lib::cgp_auto_dispatch(attr.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Name a string as a type, such as the name of a field.
///
/// Two symbols with the same text are the same type. `Symbol!("name")` is the tag of a field
/// `name`, and an unnamed field has `Index<0>` or another position instead. The type spells the
/// text as a list of characters, so `Symbol!("hi")` is `Symbol<2, Chars<'h', Chars<'i', Nil>>>`.
///
/// # Example
///
/// ```rust
/// use cgp::core::field::traits::HasField;
/// use cgp::prelude::*;
///
/// #[derive(HasField)]
/// pub struct Person {
///     pub name: String,
/// }
///
/// let person = Person { name: "Ada".to_owned() };
/// assert_eq!(person.get_field(PhantomData::<Symbol!("name")>), "Ada");
/// ```
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/symbol
#[proc_macro]
#[allow(non_snake_case)]
pub fn Symbol(body: TokenStream) -> TokenStream {
    cgp_macro_lib::Symbol(body.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Build a list of types as one type, such as the fields of a struct or the steps of a pipeline.
///
/// `Product![u32, bool]` is `Cons<u32, Cons<bool, Nil>>`, and `Product![]` is `Nil`. The macro
/// [`product!`] builds a value of such a type.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// let list: Product![u32, bool] = product![1, true];
/// assert_eq!(list, product![1, true]);
/// ```
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/product
#[proc_macro]
#[allow(non_snake_case)]
pub fn Product(body: TokenStream) -> TokenStream {
    cgp_macro_lib::Product(body.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Build a value of a type that [`Product!`](macro@Product) builds.
///
/// `product![1, true]` is `Cons(1, Cons(true, Nil))`.
///
/// # Example
///
/// ```rust
/// use cgp::core::field::types::{Cons, Nil};
/// use cgp::prelude::*;
///
/// let list: Product![u32, bool] = product![1, true];
///
/// let Cons(number, Cons(flag, Nil)) = list;
/// assert_eq!((number, flag), (1, true));
/// ```
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/product
#[proc_macro]
pub fn product(body: TokenStream) -> TokenStream {
    cgp_macro_lib::product(body.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Build a choice among several types as one type, such as the variants of an enum.
///
/// `Sum![u32, bool]` is `Either<u32, Either<bool, Void>>`, and `Sum![]` is `Void`, which has no
/// value.
///
/// # Example
///
/// ```rust
/// use cgp::core::field::types::Either;
/// use cgp::prelude::*;
///
/// let number: Sum![u32, bool] = Either::Left(1);
/// let flag: Sum![u32, bool] = Either::Right(Either::Left(true));
/// assert_ne!(number, flag);
/// ```
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/sum
#[proc_macro]
#[allow(non_snake_case)]
pub fn Sum(body: TokenStream) -> TokenStream {
    cgp_macro_lib::Sum(body.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Build the shape of a struct from the body of its declaration: the type that
/// `#[derive(HasFields)]` gives as its `Fields`.
///
/// The shape is a list with one entry for each field, tagged with the field's name, or with its
/// position in a body such as `Struct!(u64, String)`.
///
/// # Example
///
/// ```rust
/// use cgp::core::field::traits::ToFields;
/// use cgp::prelude::*;
///
/// #[derive(HasFields)]
/// pub struct Person {
///     pub name: String,
///     pub age: u8,
/// }
///
/// let person = Person { name: "Ada".to_owned(), age: 36 };
/// let _fields: Struct! { name: String, age: u8 } = person.to_fields();
/// ```
///
/// The same type is `Product![Field<Symbol!("name"), String>, Field<Symbol!("age"), u8>]`.
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/struct
#[proc_macro]
#[allow(non_snake_case)]
pub fn Struct(body: TokenStream) -> TokenStream {
    cgp_macro_lib::Struct(body.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Build the shape of an enum from the body of its declaration: the type that
/// `#[derive(HasFields)]` gives as its `Fields`.
///
/// The shape is a choice with one entry for each variant, tagged with the variant's name. A
/// variant with one unnamed field holds that field's type, and any other holds the shape that
/// [`Struct!`](macro@Struct) gives its fields.
///
/// # Example
///
/// ```rust
/// use cgp::core::field::traits::ToFields;
/// use cgp::prelude::*;
///
/// #[derive(HasFields)]
/// pub enum Shape {
///     Circle(f64),
///     Rectangle { width: f64, height: f64 },
/// }
///
/// let shape = Shape::Rectangle { width: 2.0, height: 3.0 };
/// let _fields: Enum! { Circle(f64), Rectangle { width: f64, height: f64 } } = shape.to_fields();
/// ```
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/enum
#[proc_macro]
#[allow(non_snake_case)]
pub fn Enum(body: TokenStream) -> TokenStream {
    cgp_macro_lib::Enum(body.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Build a path as a type, which leads a component lookup through namespaces and prefixes.
///
/// A segment in lowercase stands for its text, as a [`Symbol!`](macro@Symbol) does. Any other
/// segment, and a primitive type such as `u32`, stands for the type that it names. The keys of
/// [`delegate_components!`](macro@delegate_components) and [`cgp_namespace!`](macro@cgp_namespace)
/// take such paths without the macro.
///
/// # Example
///
/// ```rust
/// use cgp::core::base::types::PathCons;
/// use cgp::core::field::types::Nil;
/// use cgp::prelude::*;
///
/// pub struct GreeterComponent;
///
/// type Route = Path!(@app.GreeterComponent);
///
/// let _: PhantomData<Route> =
///     PhantomData::<PathCons<Symbol!("app"), PathCons<GreeterComponent, Nil>>>;
/// ```
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/macros/path
#[proc_macro]
#[allow(non_snake_case)]
pub fn Path(body: TokenStream) -> TokenStream {
    cgp_macro_lib::Path(body.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Give access to each field of a struct by its name, so that providers can read it.
///
/// The derive generates one `HasField` and one `HasFieldMut` impl for each field, with a tag such
/// as `Symbol!("name")`, or `Index<0>` for an unnamed field. An `#[implicit]` argument and a
/// getter trait read fields through these impls.
///
/// # Example
///
/// ```rust
/// use cgp::prelude::*;
///
/// #[cgp_fn]
/// pub fn greet(&self, #[implicit] name: &str) -> String {
///     format!("Hello, {name}!")
/// }
///
/// #[derive(HasField)]
/// pub struct Person {
///     pub name: String,
/// }
///
/// let person = Person { name: "Ada".to_owned() };
/// assert_eq!(person.greet(), "Hello, Ada!");
/// ```
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/derives/derive_has_field
#[proc_macro_derive(HasField)]
pub fn derive_fields(item: TokenStream) -> TokenStream {
    cgp_macro_lib::derive_has_field(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Describe all fields of a struct, or all variants of an enum, as one type, with the conversions
/// to and from it.
///
/// The type is the associated type `Fields` of the trait `HasFields`, and
/// [`Struct!`](macro@Struct) and [`Enum!`](macro@Enum) write the same type. Generic code can go
/// through it entry by entry, without knowing the struct or enum.
///
/// # Example
///
/// ```rust
/// use cgp::core::field::traits::{FromFields, ToFields};
/// use cgp::prelude::*;
///
/// #[derive(Debug, PartialEq, HasFields)]
/// pub struct Point {
///     pub x: i32,
///     pub y: i32,
/// }
///
/// let fields: Struct! { x: i32, y: i32 } = Point { x: 1, y: 2 }.to_fields();
/// assert_eq!(Point::from_fields(fields), Point { x: 1, y: 2 });
/// ```
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/derives/derive_has_fields
#[proc_macro_derive(HasFields)]
pub fn derive_has_fields(item: TokenStream) -> TokenStream {
    cgp_macro_lib::derive_has_fields(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Generate a builder for a struct, whose type records the fields that are set.
///
/// Its method `finalize_build` needs every field, so a missing one is a compile error.
/// [`#[derive(CgpRecord)]`](macro@CgpRecord) and [`#[derive(CgpData)]`](macro@CgpData) include
/// this derive.
///
/// # Example
///
/// ```rust
/// use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
/// use cgp::prelude::*;
///
/// #[derive(Debug, PartialEq, BuildField)]
/// pub struct Point {
///     pub x: i32,
///     pub y: i32,
/// }
///
/// let point = Point::builder()
///     .build_field(PhantomData::<Symbol!("x")>, 1)
///     .build_field(PhantomData::<Symbol!("y")>, 2)
///     .finalize_build();
/// assert_eq!(point, Point { x: 1, y: 2 });
/// ```
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/derives/derive_build_field
#[proc_macro_derive(BuildField)]
pub fn derive_builder(item: TokenStream) -> TokenStream {
    cgp_macro_lib::derive_build_field(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Generate an extractor for an enum, which takes one variant at a time and records in its type
/// which ones are left.
///
/// Once every variant was tried, nothing is left, so the compiler accepts the match without a
/// wildcard. [`#[derive(CgpVariant)]`](macro@CgpVariant) and [`#[derive(CgpData)]`](macro@CgpData)
/// include this derive.
///
/// # Example
///
/// ```rust
/// use cgp::core::field::traits::{ExtractField, FinalizeExtractResult, HasExtractor};
/// use cgp::prelude::*;
///
/// #[derive(ExtractField)]
/// pub enum Id {
///     Number(u64),
///     Name(String),
/// }
///
/// fn describe(id: Id) -> String {
///     match id.to_extractor().extract_field(PhantomData::<Symbol!("Number")>) {
///         Ok(number) => format!("number {number}"),
///         Err(rest) => {
///             let name = rest
///                 .extract_field(PhantomData::<Symbol!("Name")>)
///                 .finalize_extract_result();
///             format!("name {name}")
///         }
///     }
/// }
///
/// assert_eq!(describe(Id::Number(7)), "number 7");
/// assert_eq!(describe(Id::Name("Ada".to_owned())), "name Ada");
/// ```
///
/// Each variant holds one unnamed field or none.
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/derives/derive_extract_field
#[proc_macro_derive(ExtractField)]
pub fn derive_extractor(item: TokenStream) -> TokenStream {
    cgp_macro_lib::derive_extract_field(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Let generic code build an enum from one of its variants, which a tag names.
///
/// [`#[derive(CgpVariant)]`](macro@CgpVariant) and [`#[derive(CgpData)]`](macro@CgpData) include
/// this derive.
///
/// # Example
///
/// ```rust
/// use cgp::core::field::traits::FromVariant;
/// use cgp::prelude::*;
///
/// #[derive(Debug, PartialEq, FromVariant)]
/// pub enum Id {
///     Number(u64),
///     Name(String),
/// }
///
/// let id = Id::from_variant(PhantomData::<Symbol!("Number")>, 7);
/// assert_eq!(id, Id::Number(7));
/// ```
///
/// Each variant holds one unnamed field or none.
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/derives/derive_from_variant
#[proc_macro_derive(FromVariant)]
pub fn derive_from_variant(item: TokenStream) -> TokenStream {
    cgp_macro_lib::derive_from_variant(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Make an enum extensible, so that generic code can build it, match it, and convert it to another
/// enum.
///
/// It is [`#[derive(CgpData)]`](macro@CgpData) for an enum alone, and includes
/// [`#[derive(HasFields)]`](macro@HasFields), [`#[derive(FromVariant)]`](macro@FromVariant), and
/// [`#[derive(ExtractField)]`](macro@ExtractField). The extractors use the wiring of the enum.
///
/// # Example
///
/// ```rust
/// use cgp::core::field::impls::CanUpcast;
/// use cgp::prelude::*;
///
/// #[derive(CgpVariant)]
/// pub enum Id {
///     Number(u64),
/// }
///
/// #[derive(Debug, PartialEq, CgpVariant)]
/// pub enum AnyId {
///     Number(u64),
///     Name(String),
/// }
///
/// let id = Id::Number(7).upcast(PhantomData::<AnyId>);
/// assert_eq!(id, AnyId::Number(7));
/// ```
///
/// Each variant holds one unnamed field or none.
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/derives/derive_cgp_variant
#[proc_macro_derive(CgpVariant)]
pub fn derive_cgp_variant(item: TokenStream) -> TokenStream {
    cgp_macro_lib::derive_cgp_variant(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Make a struct extensible, so that generic code can read its fields and build it field by field.
///
/// It is [`#[derive(CgpData)]`](macro@CgpData) for a struct alone, and includes
/// [`#[derive(HasField)]`](macro@HasField), [`#[derive(HasFields)]`](macro@HasFields), and
/// [`#[derive(BuildField)]`](macro@BuildField). The partial records of a build use the wiring of
/// the struct.
///
/// # Example
///
/// ```rust
/// use cgp::core::field::impls::CanBuildFrom;
/// use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
/// use cgp::prelude::*;
///
/// #[derive(CgpRecord)]
/// pub struct Person {
///     pub name: String,
/// }
///
/// #[derive(Debug, PartialEq, CgpRecord)]
/// pub struct Employee {
///     pub name: String,
///     pub id: u64,
/// }
///
/// let employee = Employee::builder()
///     .build_from(Person { name: "Ada".to_owned() })
///     .build_field(PhantomData::<Symbol!("id")>, 7)
///     .finalize_build();
/// assert_eq!(employee, Employee { name: "Ada".to_owned(), id: 7 });
/// ```
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/derives/derive_cgp_record
#[proc_macro_derive(CgpRecord)]
pub fn derive_cgp_record(item: TokenStream) -> TokenStream {
    cgp_macro_lib::derive_cgp_record(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Make a struct or an enum extensible, so that generic code can read, build, match, and convert
/// it.
///
/// On a struct, it is [`#[derive(CgpRecord)]`](macro@CgpRecord), and on an enum
/// [`#[derive(CgpVariant)]`](macro@CgpVariant).
///
/// # Example
///
/// ```rust
/// use cgp::core::field::impls::{CanBuildFrom, CanUpcast};
/// use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
/// use cgp::prelude::*;
///
/// #[derive(CgpData)]
/// pub struct Size {
///     pub width: u32,
///     pub height: u32,
/// }
///
/// #[derive(CgpData)]
/// pub struct Style {
///     pub color: String,
/// }
///
/// #[derive(CgpData)]
/// pub struct Window {
///     pub width: u32,
///     pub height: u32,
///     pub color: String,
/// }
///
/// // A window takes its fields from two smaller structs.
/// let window = Window::builder()
///     .build_from(Size { width: 800, height: 600 })
///     .build_from(Style { color: "blue".to_owned() })
///     .finalize_build();
/// assert_eq!((window.height, window.color.as_str()), (600, "blue"));
///
/// #[derive(CgpData)]
/// pub enum Click {
///     Pressed(u8),
/// }
///
/// #[derive(Debug, PartialEq, CgpData)]
/// pub enum Event {
///     Pressed(u8),
///     Closed,
/// }
///
/// // An enum becomes one that has its variants and more.
/// let event = Click::Pressed(1).upcast(PhantomData::<Event>);
/// assert_eq!(event, Event::Pressed(1));
/// ```
///
/// See the [reference].
///
/// [reference]: https://contextgeneric.dev/docs/reference/derives/derive_cgp_data
#[proc_macro_derive(CgpData)]
pub fn derive_cgp_data(item: TokenStream) -> TokenStream {
    cgp_macro_lib::derive_cgp_data(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
