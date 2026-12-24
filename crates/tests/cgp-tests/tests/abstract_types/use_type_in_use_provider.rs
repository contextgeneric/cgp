//! A `#[use_provider]` bound may name a type that `#[use_type]` imports. The generated bound names
//! the type through its trait, as `Inner: Encoder<Self, <Self as HasMessageType>::Message>`.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_provider.md.

use cgp::prelude::*;
use cgp_macro_test_util::{snapshot_cgp_fn, snapshot_cgp_impl};

#[cgp_type]
pub trait HasMessageType {
    type Message;
}

#[cgp_component(Encoder)]
pub trait CanEncode<Value> {
    fn encode(&self, value: &Value) -> String;
}

#[cgp_component(MessageSender)]
#[use_type(HasMessageType.Message)]
pub trait CanSendMessage {
    fn send(&self, message: &Message) -> String;
}

#[cgp_impl(new EncodeNumber)]
impl Encoder<u32> {
    fn encode(&self, value: &u32) -> String {
        format!("#{value}")
    }
}

// Shows: the provider impl requires
//   `Inner: Encoder<__Context__, <__Context__ as HasMessageType>::Message>`.
snapshot_cgp_impl! {
    #[cgp_impl(new SendEncoded<Inner>)]
    #[use_type(HasMessageType.Message)]
    #[use_provider(Inner: Encoder<Message>)]
    impl<Inner> MessageSender {
        fn send(&self, message: &Message) -> String {
            format!("sent {}", Inner::encode(self, message))
        }
    }

    expand_send_encoded(output) {
        insta::assert_snapshot!(output, @r#"
        impl<__Context__, Inner> MessageSender<__Context__> for SendEncoded<Inner>
        where
            __Context__: HasMessageType,
            Inner: Encoder<__Context__, <__Context__ as HasMessageType>::Message>,
        {
            fn send(
                __context__: &__Context__,
                message: &<__Context__ as HasMessageType>::Message,
            ) -> String {
                format!("sent {}", Inner::encode(__context__, message))
            }
        }
        impl<__Context__, Inner> IsProviderFor<MessageSenderComponent, __Context__, ()>
        for SendEncoded<Inner>
        where
            __Context__: HasMessageType,
            Inner: Encoder<__Context__, <__Context__ as HasMessageType>::Message>,
        {}
        ///Provider `SendEncoded` for [`MessageSender`].
        pub struct SendEncoded<Inner>(pub ::core::marker::PhantomData<Inner>);
        "#);
    }
}

// Shows: the impl requires `Inner: Encoder<Self, <Self as HasMessageType>::Message>`.
snapshot_cgp_fn! {
    #[cgp_fn]
    #[use_type(HasMessageType.Message)]
    #[use_provider(Inner: Encoder<Message>)]
    pub fn encode_with<Inner>(&self, message: &Message) -> String {
        Inner::encode(self, message)
    }

    expand_encode_with(output) {
        insta::assert_snapshot!(output, @"
        ///The trait for the `encode_with` operation.
        pub trait EncodeWith<Inner>: HasMessageType {
            ///The `encode_with` operation.
            fn encode_with(&self, message: &<Self as HasMessageType>::Message) -> String;
        }
        impl<__Context__, Inner> EncodeWith<Inner> for __Context__
        where
            Self: HasMessageType,
            Inner: Encoder<Self, <Self as HasMessageType>::Message>,
        {
            fn encode_with(&self, message: &<Self as HasMessageType>::Message) -> String {
                Inner::encode(self, message)
            }
        }
        ");
    }
}

pub struct App;

delegate_components! {
    App {
        MessageTypeProviderComponent: UseType<u32>,
        MessageSenderComponent: SendEncoded<EncodeNumber>,
    }
}

check_components! {
    App {
        MessageSenderComponent,
    }
}

// Property: an inner provider whose bound names an imported type takes a value of the context's
//   wired type, whether a provider or a function calls it.
#[test]
fn inner_provider_takes_the_imported_type() {
    assert_eq!(App.send(&7), "sent #7");
    assert_eq!(EncodeWith::<EncodeNumber>::encode_with(&App, &7), "#7");
}
