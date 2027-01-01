/// Declares a marker struct that prints a `cgp` item's path when it is quoted.
#[macro_export]
macro_rules! export_construct {
    ( $from:ident => $to:ident ) => {
        #[doc = concat!("The marker of `", stringify!($to), "`.")]
        pub struct $from;

        impl $crate::vendor::ToTokens for $from {
            fn to_tokens(&self, tokens: &mut $crate::vendor::TokenStream) {
                tokens.extend($crate::vendor::quote! { ::cgp::macro_prelude::$to })
            }
        }
    };
    ( $ident:ident ) => {
        $crate::export_construct! { $ident => $ident }
    };
}

/// Declares several marker structs with [`export_construct!`].
#[macro_export]
macro_rules! export_constructs {
    ( $( $from:ident $( => $to:ident )? ),* $(,)? ) => {
        $( $crate::export_construct! { $from $( => $to )* } )*
    };
}
