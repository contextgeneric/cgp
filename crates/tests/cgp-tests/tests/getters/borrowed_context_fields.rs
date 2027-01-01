//! A getter that lends part of a field, as a slice or through `UseFieldRef`, serves a context whose
//! field holds a borrow of any length.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_getter.md.

use cgp::core::component::{UseFields, WithProvider};
use cgp::core::field::impls::{UseField, UseFieldRef, WithFieldRef};
use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasItems {
    fn items(&self) -> &[u8];
}

#[cgp_auto_getter]
pub trait HasItemsMut {
    fn items_mut(&mut self) -> &mut [u8];
}

#[cgp_getter]
pub trait HasBytes {
    fn bytes(&self) -> &[u8];
}

#[cgp_getter]
pub trait HasBytesMut {
    fn bytes_mut(&mut self) -> &mut [u8];
}

#[cgp_getter]
pub trait HasList {
    fn list(&self) -> &Vec<u8>;
}

/// A wrapper that lends the list it borrows.
pub struct Borrowed<'a>(pub &'a Vec<u8>);

impl AsRef<Vec<u8>> for Borrowed<'_> {
    fn as_ref(&self) -> &Vec<u8> {
        self.0
    }
}

macro_rules! shared_context {
    ($name:ident, $bytes:ty) => {
        #[derive(HasField)]
        pub struct $name<'a> {
            pub items: &'a [u8],
            pub bytes: &'a [u8],
            pub list: Borrowed<'a>,
        }

        delegate_components! {
            <'a> $name<'a> {
                BytesGetterComponent: $bytes,
                ListGetterComponent: WithFieldRef<Symbol!("list"), Vec<u8>>,
            }
        }

        // Property: the wiring passes a check for every lifetime.
        check_components! {
            <'a> $name<'a> {
                [BytesGetterComponent, ListGetterComponent],
            }
        }

        impl<'a> $name<'a> {
            fn check(items: &'a Vec<u8>) {
                let context = Self {
                    items,
                    bytes: items,
                    list: Borrowed(items),
                };

                assert_eq!(context.items(), items);
                assert_eq!(context.bytes(), items);
                assert_eq!(context.list(), items);
            }
        }
    };
}

shared_context!(ByName, UseFields);
shared_context!(ByTag, UseField<Symbol!("items")>);
shared_context!(ByProvider, WithProvider<UseField<Symbol!("items")>>);

// Property: for all borrows 'a, a getter lends from a field that holds a borrow for 'a, through
// each provider that a context can wire.
#[test]
fn shared_getters_accept_a_local_borrow() {
    let items = vec![1, 2];

    ByName::check(&items);
    ByTag::check(&items);
    ByProvider::check(&items);
}

macro_rules! mutable_context {
    ($name:ident, $bytes:ty) => {
        #[derive(HasField)]
        pub struct $name<'a> {
            pub items_mut: &'a mut [u8],
            pub bytes_mut: &'a mut [u8],
        }

        delegate_components! {
            <'a> $name<'a> {
                BytesMutGetterComponent: $bytes,
            }
        }

        impl $name<'_> {
            fn check() {
                let mut items = vec![1, 2];
                let mut bytes = vec![3, 4];

                let mut context = $name {
                    items_mut: &mut items,
                    bytes_mut: &mut bytes,
                };
                context.items_mut()[0] = 5;
                context.bytes_mut()[1] = 6;

                assert_eq!((items, bytes), (vec![5, 2], vec![3, 6]));
            }
        }
    };
}

mutable_context!(MutByName, UseFields);
mutable_context!(MutByTag, UseField<Symbol!("bytes_mut")>);
mutable_context!(MutByProvider, WithProvider<UseField<Symbol!("bytes_mut")>>);

// Property: the same for a mutable slice.
#[test]
fn mutable_getters_accept_a_local_borrow() {
    MutByName::check();
    MutByTag::check();
    MutByProvider::check();
}

/// A wrapper that lends the list it borrows, also mutably.
pub struct BorrowedMut<'a>(pub &'a mut Vec<u8>);

impl AsRef<Vec<u8>> for BorrowedMut<'_> {
    fn as_ref(&self) -> &Vec<u8> {
        self.0
    }
}

impl AsMut<Vec<u8>> for BorrowedMut<'_> {
    fn as_mut(&mut self) -> &mut Vec<u8> {
        self.0
    }
}

#[derive(HasField)]
pub struct ListOwner<'a> {
    pub list: BorrowedMut<'a>,
}

// Property: `UseFieldRef` lends a mutable reference from a field that holds a local `&mut`.
#[test]
fn use_field_ref_lends_mutably_from_a_local_borrow() {
    use cgp::core::field::traits::MutFieldGetter;

    let mut list = vec![1];
    let mut owner = ListOwner {
        list: BorrowedMut(&mut list),
    };

    <UseFieldRef<Symbol!("list"), Vec<u8>> as MutFieldGetter<_, ()>>::get_field_mut(
        &mut owner,
        PhantomData,
    )
    .push(2);

    assert_eq!(list, [1, 2]);
}
