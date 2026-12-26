//! The expansion of a chain of sources, where each implicit argument reads from the one before it.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp_macro_test_util::snapshot_cgp_fn;

pub trait HasServerTypes {
    type Config;
    type Server;
}

// Shows: one bound on `Config` and one on `Server`, each named through its trait, and two bindings
// in argument order, where `server` reads from `config` and `port` reads from `server`.
snapshot_cgp_fn! {
    #[cgp_fn]
    #[use_type(HasServerTypes.Config, HasServerTypes.Server)]
    pub fn server_port(
        &self,
        config: &Config,
        #[implicit(in config)] server: &Server,
        #[implicit(in server)] port: &u16,
    ) -> u16 {
        *port
    }

    expand_server_port(output) {
        insta::assert_snapshot!(output, @"
        ///The trait for the `server_port` operation.
        pub trait ServerPort: HasServerTypes + HasServerTypes {
            ///The `server_port` operation.
            fn server_port(&self, config: &<Self as HasServerTypes>::Config) -> u16;
        }
        impl<__Context__> ServerPort for __Context__
        where
            <Self as HasServerTypes>::Config: HasField<
                Symbol<
                    6,
                    Chars<'s', Chars<'e', Chars<'r', Chars<'v', Chars<'e', Chars<'r', Nil>>>>>>,
                >,
                Value = <Self as HasServerTypes>::Server,
            >,
            <Self as HasServerTypes>::Server: HasField<
                Symbol<4, Chars<'p', Chars<'o', Chars<'r', Chars<'t', Nil>>>>>,
                Value = u16,
            >,
            Self: HasServerTypes,
            Self: HasServerTypes,
        {
            fn server_port(&self, config: &<Self as HasServerTypes>::Config) -> u16 {
                let server: &<Self as HasServerTypes>::Server = HasField::get_field(
                    config,
                    ::core::marker::PhantomData::<
                        Symbol<
                            6,
                            Chars<
                                's',
                                Chars<'e', Chars<'r', Chars<'v', Chars<'e', Chars<'r', Nil>>>>>,
                            >,
                        >,
                    >,
                );
                let port: &u16 = HasField::get_field(
                    server,
                    ::core::marker::PhantomData::<
                        Symbol<4, Chars<'p', Chars<'o', Chars<'r', Chars<'t', Nil>>>>>,
                    >,
                );
                *port
            }
        }
        ");
    }
}
