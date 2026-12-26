//! `#[cgp_module]` rejects the input its design excludes, each with a spanned message: a module
//! without an inline body; an item other than a struct, an enum, a type alias, a function, or a
//! `use` declaration; a restricted visibility; a companion attribute on an item; `#[bounds]` on a
//! function or a private type; a `pub` module type with a lifetime parameter; two functions that
//! read one field of one type as different types; an implicit argument, or a source of one, that
//! names its function's generic parameter; and each name that would mean two things in the
//! expansion. Every case pins its message, so an input that starts failing for another reason
//! fails the test. The last test checks a near miss beside each rejection, which the macro must
//! accept.
//!
//! Property: for every input the design excludes, `#[cgp_module]` returns `Err` with the message
//! its case pins, from the check named in the case's label; for each near miss it returns `Ok`.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_module.md (Tests) for these failure
//! cases.

use proc_macro2::TokenStream;
use quote::quote;

use super::assert_macro_rejects_with;

/// Runs the `#[cgp_module]` entrypoint on `attr` and `body`.
fn cgp_module(attr: TokenStream, body: TokenStream) -> syn::Result<TokenStream> {
    cgp_macro_lib::cgp_module(attr, body)
}

#[test]
fn rejects_a_module_without_an_inline_body() {
    assert_macro_rejects_with(
        "cgp_module on `mod transfers;`",
        "`#[cgp_module]` needs an inline module body, as in `mod transfers { ... }`",
        || {
            cgp_module(
                quote!(),
                quote!(
                    pub mod transfers;
                ),
            )
        },
    );
}

#[test]
fn rejects_each_unsupported_item_kind() {
    // Inputs: one item of every kind outside structs, enums, type aliases, functions, and `use`
    // declarations, each alone in an otherwise valid module.
    let items = [
        (
            "a trait",
            quote!(
                pub trait Check {}
            ),
        ),
        ("an impl block", quote!(impl Amount {})),
        (
            "a const",
            quote!(
                pub const LIMIT: u64 = 1;
            ),
        ),
        (
            "a static",
            quote!(
                static LIMIT: u64 = 1;
            ),
        ),
        (
            "a macro definition",
            quote!(
                macro_rules! limit {
                    () => {};
                }
            ),
        ),
        ("a macro invocation", quote!(limit!();)),
        (
            "a nested module",
            quote!(
                mod inner {}
            ),
        ),
        (
            "an extern crate",
            quote!(
                extern crate alloc;
            ),
        ),
    ];

    for (label, item) in items {
        assert_macro_rejects_with(
            label,
            "`#[cgp_module]` accepts only structs, enums, type aliases, functions, and `use` \
             declarations; move this item out of the module",
            || {
                cgp_module(
                    quote!(),
                    quote! {
                        pub mod transfers {
                            pub struct Amount;
                            #item
                        }
                    },
                )
            },
        );
    }
}

#[test]
fn rejects_restricted_visibilities() {
    // Inputs: a restricted function, struct, and type alias, each in a different restriction.
    let items = [
        (
            "a `pub(crate)` function",
            quote!(
                pub(crate) fn limit() {}
            ),
        ),
        (
            "a `pub(crate)` struct",
            quote!(
                pub(crate) struct Amount;
            ),
        ),
        (
            "a `pub(super)` type alias",
            quote!(
                pub(super) type Name = String;
            ),
        ),
    ];

    for (label, item) in items {
        assert_macro_rejects_with(
            label,
            "`#[cgp_module]` accepts only `pub` and private items; a restricted visibility such \
             as `pub(crate)` is not supported",
            || cgp_module(quote!(), quote!(pub mod transfers { #item })),
        );
    }
}

#[test]
fn rejects_companion_attributes_on_items() {
    // Inputs: every module-level attribute on a function, and one on a struct.
    let attributes = [
        quote!(#[uses(CanCheck)]),
        quote!(#[use_type(HasCurrencyType.Currency)]),
        quote!(#[extend(CanCheck)]),
        quote!(#[extend_where(Self: CanCheck)]),
        quote!(#[impl_generics(T: Clone)]),
        quote!(#[use_provider(P: Checker)]),
        quote!(#[handle_error]),
        quote!(#[handle_log]),
        quote!(#[generics(T)]),
    ];

    for attribute in attributes {
        let name = attribute.to_string();
        let name = name
            .trim_start_matches("# [")
            .split([' ', ']'])
            .next()
            .expect("an attribute has a name")
            .to_string();

        assert_macro_rejects_with(
            &format!("`#[{name}]` on a function"),
            &format!(
                "`#[{name}]` applies to every item of a `#[cgp_module]` module; write it on the \
                 module instead"
            ),
            || {
                cgp_module(
                    quote!(),
                    quote! {
                        pub mod transfers {
                            #attribute
                            pub fn limit(&self) {}
                        }
                    },
                )
            },
        );
    }

    assert_macro_rejects_with(
        "`#[uses]` on a struct",
        "`#[uses]` applies to every item of a `#[cgp_module]` module; write it on the module \
         instead",
        || {
            cgp_module(
                quote!(),
                quote! {
                    pub mod transfers {
                        #[uses(CanCheck)]
                        pub struct Amount;
                    }
                },
            )
        },
    );
}

#[test]
fn rejects_bounds_outside_a_public_type() {
    assert_macro_rejects_with(
        "`#[bounds]` on a function",
        "`#[bounds]` declares the bounds of a module type's associated type, so it goes on a \
         `pub` struct, enum, or type alias, not on a function",
        || {
            cgp_module(
                quote!(),
                quote! {
                    pub mod transfers {
                        #[bounds(Clone)]
                        pub fn limit(&self) {}
                    }
                },
            )
        },
    );

    assert_macro_rejects_with(
        "`#[bounds]` on a private struct",
        "`#[bounds]` declares the bounds of the type's associated type, which only a `pub` \
         module type has",
        || {
            cgp_module(
                quote!(),
                quote! {
                    pub mod transfers {
                        #[bounds(Clone)]
                        struct Mismatch;
                    }
                },
            )
        },
    );
}

#[test]
fn rejects_a_public_type_with_a_lifetime() {
    // Concern: a public `View<'a>` becomes a generic associated type that needs `where Self: 'a`
    // on the type and on every method naming it (`E0309`, `E0311`, probe p27).
    // Handled: the macro rejects it at expansion; a private `View<'a>` stays out of the trait and
    // is accepted, as the near-miss test checks.
    assert_macro_rejects_with(
        "a `pub` struct with a lifetime",
        "a `pub` module type cannot take a lifetime parameter, since its associated type would \
         need bounds the module does not write; make the type private, or remove the lifetime",
        || {
            cgp_module(
                quote!(),
                quote! {
                    pub mod transfers {
                        pub struct View<'a> {
                            pub name: &'a str,
                        }
                    }
                },
            )
        },
    );
}

#[test]
fn rejects_implicit_arguments_that_disagree_on_a_field_type() {
    // Concern: both functions' `HasField` bounds join one `where` clause, so `count: u32` and
    // `count: u64` would demand two values for one field (`E0284`).
    // Handled: reject_conflicting_implicit_fields compares the pinned field types across
    // functions.
    assert_macro_rejects_with(
        "`count` read as `u32` and `u64`",
        "the implicit argument `count` reads its field as `u64` here and as `u32` in another \
         function; every function of a module must read a field as one type",
        || {
            cgp_module(
                quote!(),
                quote! {
                    pub mod counters {
                        pub fn small(&self, #[implicit] count: u32) -> u32 {
                            count
                        }

                        pub fn large(&self, #[implicit] count: &u64) -> u64 {
                            *count
                        }
                    }
                },
            )
        },
    );
}

#[test]
fn rejects_an_implicit_argument_that_names_a_method_generic() {
    assert_macro_rejects_with(
        "an implicit `Vec<T>` under `fn first<T>`",
        "the implicit argument `items` names the function's generic parameter `T`, which the \
         module's shared `where` clause cannot see; read the field with a concrete type",
        || {
            cgp_module(
                quote!(),
                quote! {
                    pub mod lists {
                        pub fn first<T: Clone>(&self, #[implicit] items: &Vec<T>) -> Option<T> {
                            items.first().cloned()
                        }
                    }
                },
            )
        },
    );
}

#[test]
fn rejects_a_getter_that_names_a_method_generic() {
    assert_macro_rejects_with(
        "a getter `CloneField<T>` under `fn first<T>`",
        "the implicit argument `items` names the function's generic parameter `T`, which the \
         module's shared `where` clause cannot see; read the field with a concrete type",
        || {
            cgp_module(
                quote!(),
                quote! {
                    pub mod lists {
                        pub fn first<T: Clone>(&self, #[implicit(CloneField<T>)] items: String) -> String {
                            items
                        }
                    }
                },
            )
        },
    );
}

#[test]
fn rejects_a_named_getter_that_disagrees_on_a_field_type() {
    assert_macro_rejects_with(
        "`name` through `CloneField` as `String` and `u32`",
        "the implicit argument `name` reads its field as `u32` here and as `String` in another \
         function; every function of a module must read a field as one type",
        || {
            cgp_module(
                quote!(),
                quote! {
                    pub mod people {
                        pub fn first(&self, #[implicit(CloneField)] name: String) -> String {
                            name
                        }

                        pub fn second(&self, #[implicit(CloneField)] name: u32) -> u32 {
                            name
                        }
                    }
                },
            )
        },
    );
}

#[test]
fn accepts_two_getters_on_one_field() {
    // Property: two named getters on one field key their predicates by the getter's tokens and
    // the field's name, so predicates on different getters cannot contradict each other.
    let module = quote! {
        pub mod people {
            pub fn cloned(&self, #[implicit(CloneField)] name: String) -> String {
                name
            }

            pub fn borrowed(
                &self,
                #[implicit(UseField<Symbol!("name")>)] name: &String,
            ) -> usize {
                name.len()
            }
        }
    };

    if let Err(error) = cgp_module(quote!(CanRead), module) {
        panic!("two getters on one field were rejected: {error}");
    }
}

#[test]
fn rejects_a_source_that_names_a_method_generic() {
    // Inputs: the function's type parameter inside a source's type and as the whole type, and its
    // lifetime, since the bound on the source's type names both kinds.
    for (generic, source) in [
        ("T", quote!(&Request<T>)),
        ("T", quote!(T)),
        ("'a", quote!(&Request<'a>)),
    ] {
        assert_macro_rejects_with(
            "a source over a generic parameter of `fn title_of<'a, T>`",
            &format!(
                "the type of `request`, the source of the implicit argument `title`, names the \
                 function's generic parameter `{generic}`, which the module's shared `where` \
                 clause cannot see; declare the parameter in the module's `#[generics]`, or give \
                 `request` a concrete type"
            ),
            || {
                cgp_module(
                    quote!(),
                    quote! {
                        pub mod requests {
                            pub fn title_of<'a, T>(
                                &self,
                                request: #source,
                                #[implicit(in request)] title: &String,
                            ) -> usize {
                                title.len()
                            }
                        }
                    },
                )
            },
        );
    }
}

/// A module whose two functions read the field `id` from an argument, the second one as `u64`.
fn two_reads_of_id(first: TokenStream, second: TokenStream) -> TokenStream {
    quote! {
        pub mod requests {
            pub fn small(&self, request: &#first, #[implicit(in request)] id: u32) -> u32 {
                id
            }

            pub fn large(&self, input: &#second, #[implicit(in input)] id: u64) -> u64 {
                id
            }

            pub fn own(&self, #[implicit] id: &String) -> usize {
                id.len()
            }
        }
    }
}

#[test]
fn rejects_sources_of_one_type_that_disagree_on_a_field_type() {
    // Concern: two functions read one field of one type through arguments of different names.
    // Handled: the conflict check compares the types that have the field, not the arguments.
    assert_macro_rejects_with(
        "`id` of `Request` as `u32` and `u64`",
        "the implicit argument `id` reads its field as `u64` here and as `u32` in another \
         function; every function of a module must read a field as one type",
        || cgp_module(quote!(), two_reads_of_id(quote!(Request), quote!(Request))),
    );
}

#[test]
fn accepts_one_field_name_on_several_types() {
    // Property: fields of one name on `Request`, `Response`, and the context do not conflict, since
    // each bound has its own owner.
    let module = two_reads_of_id(quote!(Request), quote!(Response));

    if let Err(error) = cgp_module(quote!(), module) {
        panic!("fields of different types were rejected: {error}");
    }
}

#[test]
fn rejects_duplicate_names() {
    // Inputs: two structs of one name under exclusive `#[cfg]`s, which the macro sees together
    // before `cfg` runs, and two functions of one name.
    assert_macro_rejects_with(
        "two `Amount` structs under exclusive cfgs",
        "the module declares `Amount` twice; each module item needs its own name, even under \
         exclusive `#[cfg]`s",
        || {
            cgp_module(
                quote!(),
                quote! {
                    pub mod transfers {
                        #[cfg(feature = "a")]
                        pub struct Amount(pub u32);
                        #[cfg(not(feature = "a"))]
                        pub struct Amount(pub u64);
                    }
                },
            )
        },
    );

    assert_macro_rejects_with(
        "two `limit` functions",
        "the module declares `limit` twice; each module item needs its own name, even under \
         exclusive `#[cfg]`s",
        || {
            cgp_module(
                quote!(),
                quote! {
                    pub mod transfers {
                        pub fn limit(&self) {}
                        fn limit(&self) {}
                    }
                },
            )
        },
    );
}

#[test]
fn rejects_each_name_collision() {
    // Inputs: one case per collision that the design's *Implementation* lists, and these:
    // - type parameters named `Context` or like a module type, which expand into `E0403` or into
    //   a body that reads the parameter as the module type;
    // - a type's own lifetime or const named like a `#[generics]` one, which the hidden item and
    //   the alias would declare twice (`E0403`, p51);
    // - a `#[generics]` parameter named like an imported alias, plain, renamed, open, `in` another
    //   context, or `#[handle_error]`'s `Error`, which the expansion reads as the import and
    //   leaves unused (`E0091`, `E0207`);
    // - the names `__Context__`, the hidden items' context parameter.
    // Each case sits in its smallest module, which no earlier check rejects, and the pinned
    // message names the check that fires.
    // The near-miss test beside it covers the accepted neighbours.
    let cases = [
        (
            "a struct named like an imported alias",
            quote!(#[use_type(HasCurrencyType.Currency)]),
            quote!(
                pub mod transfers {
                    pub struct Currency;
                }
            ),
            "the module type `Currency` takes the name of an abstract type the module imports; \
             rename it",
        ),
        (
            "a struct named `Error` under `#[handle_error]`",
            quote!(#[handle_error]),
            quote!(
                pub mod transfers {
                    pub struct Error;
                }
            ),
            "the module type `Error` takes the name of an abstract type the module imports; \
             rename it",
        ),
        (
            "a struct named like a `#[generics]` parameter",
            quote!(#[generics(T)]),
            quote!(
                pub mod transfers {
                    pub struct T;
                }
            ),
            "the module type `T` takes the name of a `#[generics]` parameter; rename it",
        ),
        (
            "a type's own lifetime named like a `#[generics]` lifetime",
            quote!(#[generics('a)]),
            quote!(
                pub mod transfers {
                    struct View<'a> {
                        name: &'a str,
                    }
                }
            ),
            "the lifetime `'a` of `View` takes the name of a `#[generics]` lifetime, which every \
             module type takes; rename it",
        ),
        (
            "a type's own const named like a `#[generics]` const",
            quote!(#[generics(const N: usize)]),
            quote!(
                pub mod transfers {
                    pub struct Codes<const N: usize> {
                        pub codes: [u8; N],
                    }
                }
            ),
            "the const parameter `N` of `Codes` takes the name of a `#[generics]` parameter; \
             rename it",
        ),
        (
            "a type parameter named like an imported alias",
            quote!(#[use_type(HasCurrencyType.Currency)]),
            quote!(
                pub mod transfers {
                    pub struct Tagged<Currency>(pub Currency);
                }
            ),
            "the type parameter `Currency` takes the name of an abstract type the module \
             imports; rename it",
        ),
        (
            "a type parameter named like a `#[generics]` parameter",
            quote!(#[generics(T)]),
            quote!(
                pub mod transfers {
                    pub struct Tagged<T> {
                        pub tag: T,
                    }
                }
            ),
            "the type parameter `T` takes the name of a `#[generics]` parameter; rename it",
        ),
        (
            "a type parameter named `Context`",
            quote!(#[use_type(HasCurrencyType.Currency)]),
            quote!(
                pub mod transfers {
                    pub struct Tagged<Context> {
                        pub currency: Currency,
                        pub tag: Context,
                    }
                }
            ),
            "the type parameter `Context` of `Tagged` takes the name of the context parameter of \
             the module's type aliases; rename it",
        ),
        (
            "a `#[generics]` parameter named `Context`",
            quote!(#[generics(Context)]),
            quote!(
                pub mod transfers {
                    pub struct Tagged {
                        pub tag: Context,
                    }
                }
            ),
            "a `#[generics]` parameter cannot be named `Context`, which names the context \
             parameter of the module's type aliases; rename it",
        ),
        (
            "a `#[generics]` parameter named like an imported alias",
            quote!(#[generics(Currency)] #[use_type(HasCurrencyType.Currency)]),
            quote!(
                pub mod transfers {
                    pub struct Tag {
                        pub currency: Currency,
                    }
                }
            ),
            "the `#[generics]` parameter `Currency` takes the name of an abstract type the module \
             imports; rename one of them",
        ),
        (
            "a `#[generics]` parameter named like a renamed import",
            quote!(#[generics(Money)] #[use_type(HasCurrencyType.{Currency as Money})]),
            quote!(
                pub mod transfers {
                    pub struct Tag {
                        pub tag: Money,
                    }
                }
            ),
            "the `#[generics]` parameter `Money` takes the name of an abstract type the module \
             imports; rename one of them",
        ),
        (
            "a `#[generics]` parameter named like an open import",
            quote!(#[generics(Amount)] #[use_type(Amounts.{open Amount})]),
            quote!(
                pub mod transfers {
                    pub struct Tag {
                        pub tag: Amount,
                    }
                }
            ),
            "the `#[generics]` parameter `Amount` takes the name of an abstract type the module \
             imports; rename one of them",
        ),
        (
            "a `#[generics]` parameter named like an import in another context",
            quote!(#[generics(Currency)] #[use_type(HasCurrencyType.Currency in Bank)]),
            quote!(
                pub mod transfers {
                    pub struct Tag {
                        pub tag: Currency,
                    }
                }
            ),
            "the `#[generics]` parameter `Currency` takes the name of an abstract type the module \
             imports; rename one of them",
        ),
        (
            "a `#[generics]` parameter named `Error` under `#[handle_error]`",
            quote!(#[generics(Error)] #[handle_error]),
            quote!(
                pub mod transfers {
                    pub struct Tag {
                        pub tag: Error,
                    }
                }
            ),
            "the `#[generics]` parameter `Error` takes the name of an abstract type the module \
             imports; rename one of them",
        ),
        (
            "a `#[generics]` parameter named `__Context__`",
            quote!(#[generics(__Context__)]),
            quote!(
                pub mod transfers {
                    pub struct Tagged {
                        pub tag: __Context__,
                    }
                }
            ),
            "a module type, a `#[generics]` parameter, or an imported alias cannot be named \
             `__Context__`, which names the context parameter of the module's hidden items; \
             rename it",
        ),
        (
            "an import renamed to `__Context__`",
            quote!(#[use_type(HasCurrencyType.{Currency as __Context__})]),
            quote!(
                pub mod transfers {
                    pub struct Price {
                        pub currency: __Context__,
                    }
                }
            ),
            "a module type, a `#[generics]` parameter, or an imported alias cannot be named \
             `__Context__`, which names the context parameter of the module's hidden items; \
             rename it",
        ),
        (
            "a struct named `__Context__`",
            quote!(),
            quote!(
                pub mod transfers {
                    pub struct __Context__;
                }
            ),
            "a module type, a `#[generics]` parameter, or an imported alias cannot be named \
             `__Context__`, which names the context parameter of the module's hidden items; \
             rename it",
        ),
        (
            "a type parameter named like a module type",
            quote!(),
            quote!(
                pub mod transfers {
                    pub struct Amount;
                    pub struct Wrap<Amount> {
                        pub inner: Amount,
                    }
                }
            ),
            "the type parameter `Amount` of `Wrap` takes the name of a module type; rename it",
        ),
        (
            "a struct named like a renamed import's own type",
            quote!(#[use_type(HasFooType.{Amount as FooAmount})]),
            quote!(
                pub mod transfers {
                    pub struct Amount;
                }
            ),
            "the module type `Amount` takes the name of the associated type \
             `HasFooType.Amount` the module imports, which makes `Self::Amount` ambiguous; \
             rename it",
        ),
        (
            "a struct named like the module's trait",
            quote!(),
            quote!(
                pub mod transfer {
                    pub struct Transfer;
                }
            ),
            "the module type `Transfer` takes the name of the module's trait; rename it, or \
             name the trait with `#[cgp_module(Name)]`",
        ),
        (
            "a struct named `Context`",
            quote!(),
            quote!(
                pub mod transfers {
                    pub struct Context;
                }
            ),
            "a module type cannot be named `Context`, which names the context parameter of \
             the module's type aliases",
        ),
        (
            "`__Amount` beside `Amount`",
            quote!(),
            quote!(
                pub mod transfers {
                    pub struct Amount;
                    pub struct __Amount;
                }
            ),
            "`__Amount` is the hidden name the module gives the type `Amount`; rename it",
        ),
        (
            "a method generic named like a module type",
            quote!(),
            quote!(
                pub mod transfers {
                    pub struct Amount;
                    pub fn wrap<Amount>(x: Amount) {}
                }
            ),
            "the generic parameter `Amount` of `wrap` takes the name of a module type; rename it",
        ),
    ];

    for (label, attributes, module, message) in cases {
        assert_macro_rejects_with(label, message, || {
            cgp_module(
                quote!(),
                quote! {
                    #attributes
                    #module
                },
            )
        });
    }
}

#[test]
fn accepts_the_near_miss_of_each_rejection() {
    // Property: the checks reject only what the design names, so each input beside a rejection
    // passes them: a struct `AmountRecord` beside `Amount`, a field named `context`, an `Error`
    // struct without `#[handle_error]`, `#[bounds]` on a `pub` struct, a private type with a
    // lifetime, a `pub(crate) use`, a `&str` and a `String` read of one field, a method generic
    // that names no module type, type parameters whose names only start with `Context` and with a
    // module type's name, and the trait named apart from a struct that shares the module's name.
    let module = quote! {
        #[use_type(HasCurrencyType.Currency)]
        pub mod transfer {
            pub(crate) use super::HasCurrencyType;

            #[bounds(Clone)]
            pub struct Amount {
                pub currency: Currency,
            }

            pub struct AmountRecord {
                pub context: String,
            }

            pub struct Error;

            struct View<'a> {
                name: &'a str,
            }

            pub struct Holder<Contexts, AmountT> {
                pub context: Contexts,
                pub amount: AmountT,
            }

            pub struct Transfer;

            pub fn name_of(&self, #[implicit] name: &str) -> String {
                name.to_owned()
            }

            pub fn owned_name(&self, #[implicit] name: String) -> String {
                name
            }

            pub fn wrap<T>(value: T) -> T {
                value
            }
        }
    };

    if let Err(error) = cgp_module(quote!(CanTransfer), module) {
        panic!("the near misses were rejected: {error}");
    }

    // Property: beside the clashes of a type's own lifetime or const with a `#[generics]` one, and
    // of a `#[generics]` parameter with an imported alias, a type named `a` beside the lifetime
    // `'a`, a private type's own lifetime and a type's own const under names of their own, and a
    // `#[generics]` parameter `Currencies` beside the import `Currency`, pass the checks.
    let generic_module = quote! {
        #[generics('a, const N: usize, Currencies)]
        #[use_type(HasCurrencyType.Currency)]
        pub mod spans {
            pub struct a {
                pub name: &'a str,
            }

            struct View<'b> {
                name: &'b str,
            }

            pub struct Codes<const M: usize> {
                pub codes: [u8; M],
                pub more: [u8; N],
            }
        }
    };

    if let Err(error) = cgp_module(quote!(), generic_module) {
        panic!("the near misses of the generics' clashes were rejected: {error}");
    }
}
