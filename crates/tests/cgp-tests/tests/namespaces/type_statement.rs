//! A `type Key = Type;` statement in a namespace, and in a context that joins one.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_namespace.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasWidthType {
    type Width;
}

#[cgp_type]
#[prefix(@app.size in DefaultNamespace)]
pub trait HasDepthType {
    type Depth;
}

// Property: G1 in `cgp_namespace!`, for a plain key and for a path: a context that joins the
//   namespace gets the types.
#[test]
fn a_namespace_binds_a_type_for_each_context() {
    use depth_type_provider::Depth;
    use width_type_provider::Width;

    cgp_namespace! {
        new SizeNamespace: DefaultNamespace {
            type Width = u32;
            type @app.size.Depth = u64;
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace SizeNamespace;
        }
    }

    pub fn has_types<C>()
    where
        C: HasWidthType<Width = u32> + HasDepthType<Depth = u64>,
    {
    }

    has_types::<App>();
}

// Property: a context in `DefaultNamespace` binds its error type by the path that `cgp` gives it.
#[test]
fn a_context_binds_its_error_type_by_path() {
    use cgp::core::error::error_type_provider::Error;

    #[derive(Debug)]
    pub struct AppError;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            type @cgp.core.error.Error = AppError;
        }
    }

    pub fn has_error<C: HasErrorType<Error = AppError>>() {}

    has_error::<App>();
}
