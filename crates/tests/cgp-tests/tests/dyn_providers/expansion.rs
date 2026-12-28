//! Canonical expansion of `#[derive_dyn]` on a `#[cgp_component]` trait.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_component.md (Snapshots) for the index
//! of `#[cgp_component]` expansion snapshots, and
//! cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md for the generated items.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_component;

// Shows: the dyn trait has the provider trait's generics, `where` clause, and associated type, a
// `&self` receiver before the context parameter, the method's `#[track_caller]`, its own doc line,
// and no `IsProviderFor` supertrait; the `AsDyn` and `UseDyn` impls forward every argument by
// qualified call; the `UseDyn` impl has an `IsProviderFor` pair with the same bounds. The dropped
// default body shows in `default_method_mut_parameter.rs`, since this trait has no default method.
snapshot_cgp_component! {
    #[cgp_component(TemplateRenderer)]
    #[derive_dyn]
    #[use_type(HasErrorType.Error)]
    pub trait CanRenderTemplate {
        type Output;

        fn render(&self, template: &str, width: usize) -> Result<Self::Output, Error>;

        #[track_caller]
        fn call_site(&self) -> u32;
    }

    expand_template_renderer(output) {
        insta::assert_snapshot!(output, @"
        pub trait CanRenderTemplate: HasErrorType {
            type Output;
            fn render(
                &self,
                template: &str,
                width: usize,
            ) -> Result<Self::Output, <Self as HasErrorType>::Error>;
            #[track_caller]
            fn call_site(&self) -> u32;
        }
        impl<__Context__> CanRenderTemplate for __Context__
        where
            __Context__: HasErrorType,
            __Context__: TemplateRenderer<__Context__>,
        {
            type Output = <__Context__ as TemplateRenderer<__Context__>>::Output;
            fn render(
                &self,
                template: &str,
                width: usize,
            ) -> Result<Self::Output, <Self as HasErrorType>::Error> {
                <__Context__ as TemplateRenderer<__Context__>>::render(self, template, width)
            }
            fn call_site(&self) -> u32 {
                <__Context__ as TemplateRenderer<__Context__>>::call_site(self)
            }
        }
        ///Provider trait for [`CanRenderTemplate`]. A provider imports this trait's component key, [`TemplateRendererComponent`], beside it.
        pub trait TemplateRenderer<
            __Context__,
        >: IsProviderFor<TemplateRendererComponent, __Context__, ()>
        where
            __Context__: HasErrorType,
        {
            type Output;
            fn render(
                __context__: &__Context__,
                template: &str,
                width: usize,
            ) -> Result<Self::Output, <__Context__ as HasErrorType>::Error>;
            #[track_caller]
            fn call_site(__context__: &__Context__) -> u32;
        }
        impl<__Provider__, __Context__> TemplateRenderer<__Context__> for __Provider__
        where
            __Context__: HasErrorType,
            __Provider__: DelegateComponent<TemplateRendererComponent>
                + IsProviderFor<TemplateRendererComponent, __Context__, ()>,
            <__Provider__ as DelegateComponent<
                TemplateRendererComponent,
            >>::Delegate: TemplateRenderer<__Context__>,
        {
            type Output = <<__Provider__ as DelegateComponent<
                TemplateRendererComponent,
            >>::Delegate as TemplateRenderer<__Context__>>::Output;
            fn render(
                __context__: &__Context__,
                template: &str,
                width: usize,
            ) -> Result<Self::Output, <__Context__ as HasErrorType>::Error> {
                <<__Provider__ as DelegateComponent<
                    TemplateRendererComponent,
                >>::Delegate as TemplateRenderer<
                    __Context__,
                >>::render(__context__, template, width)
            }
            fn call_site(__context__: &__Context__) -> u32 {
                <<__Provider__ as DelegateComponent<
                    TemplateRendererComponent,
                >>::Delegate as TemplateRenderer<__Context__>>::call_site(__context__)
            }
        }
        ///Component marker for [`CanRenderTemplate`].
        pub struct TemplateRendererComponent;
        ///Dyn-compatible trait for [`CanRenderTemplate`]. A context stores a value of it in a field and wires [`TemplateRendererComponent`] to `UseDyn`.
        pub trait DynTemplateRenderer<__Context__>
        where
            __Context__: HasErrorType,
        {
            type Output;
            fn render(
                &self,
                __context__: &__Context__,
                template: &str,
                width: usize,
            ) -> Result<Self::Output, <__Context__ as HasErrorType>::Error>;
            #[track_caller]
            fn call_site(&self, __context__: &__Context__) -> u32;
        }
        impl<__Context__, __Provider__> DynTemplateRenderer<__Context__> for AsDyn<__Provider__>
        where
            __Context__: HasErrorType,
            __Provider__: TemplateRenderer<__Context__>,
        {
            type Output = <__Provider__ as TemplateRenderer<__Context__>>::Output;
            fn render(
                &self,
                __context__: &__Context__,
                template: &str,
                width: usize,
            ) -> Result<Self::Output, <__Context__ as HasErrorType>::Error> {
                <__Provider__ as TemplateRenderer<
                    __Context__,
                >>::render(__context__, template, width)
            }
            fn call_site(&self, __context__: &__Context__) -> u32 {
                <__Provider__ as TemplateRenderer<__Context__>>::call_site(__context__)
            }
        }
        impl<__Context__> TemplateRenderer<__Context__> for UseContext
        where
            __Context__: HasErrorType,
            __Context__: CanRenderTemplate,
        {
            type Output = <__Context__ as CanRenderTemplate>::Output;
            fn render(
                __context__: &__Context__,
                template: &str,
                width: usize,
            ) -> Result<Self::Output, <__Context__ as HasErrorType>::Error> {
                <__Context__ as CanRenderTemplate>::render(__context__, template, width)
            }
            fn call_site(__context__: &__Context__) -> u32 {
                <__Context__ as CanRenderTemplate>::call_site(__context__)
            }
        }
        impl<__Context__> IsProviderFor<TemplateRendererComponent, __Context__, ()>
        for UseContext
        where
            __Context__: HasErrorType,
            __Context__: CanRenderTemplate,
        {}
        impl<__Context__, __Components__, __Path__> TemplateRenderer<__Context__>
        for RedirectLookup<__Components__, __Path__>
        where
            __Context__: HasErrorType,
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: TemplateRenderer<__Context__>,
        {
            type Output = <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as TemplateRenderer<__Context__>>::Output;
            fn render(
                __context__: &__Context__,
                template: &str,
                width: usize,
            ) -> Result<Self::Output, <__Context__ as HasErrorType>::Error> {
                <<__Components__ as DelegateComponent<
                    __Path__,
                >>::Delegate as TemplateRenderer<
                    __Context__,
                >>::render(__context__, template, width)
            }
            fn call_site(__context__: &__Context__) -> u32 {
                <<__Components__ as DelegateComponent<
                    __Path__,
                >>::Delegate as TemplateRenderer<__Context__>>::call_site(__context__)
            }
        }
        impl<
            __Context__,
            __Components__,
            __Path__,
        > IsProviderFor<TemplateRendererComponent, __Context__, ()>
        for RedirectLookup<__Components__, __Path__>
        where
            __Context__: HasErrorType,
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: IsProviderFor<TemplateRendererComponent, __Context__, ()>
                + TemplateRenderer<__Context__>,
        {}
        impl<__Context__, __Tag__, __Value__, __Dyn__> TemplateRenderer<__Context__>
        for UseDyn<__Tag__>
        where
            __Context__: HasErrorType,
            __Context__: HasField<__Tag__, Value = __Value__>,
            __Value__: ::core::ops::Deref<Target = __Dyn__>,
            __Dyn__: ?Sized + DynTemplateRenderer<__Context__>,
        {
            type Output = <__Dyn__ as DynTemplateRenderer<__Context__>>::Output;
            fn render(
                __context__: &__Context__,
                template: &str,
                width: usize,
            ) -> Result<Self::Output, <__Context__ as HasErrorType>::Error> {
                <__Dyn__ as DynTemplateRenderer<
                    __Context__,
                >>::render(
                    ::core::ops::Deref::deref(
                        HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>),
                    ),
                    __context__,
                    template,
                    width,
                )
            }
            fn call_site(__context__: &__Context__) -> u32 {
                <__Dyn__ as DynTemplateRenderer<
                    __Context__,
                >>::call_site(
                    ::core::ops::Deref::deref(
                        HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>),
                    ),
                    __context__,
                )
            }
        }
        impl<
            __Context__,
            __Tag__,
            __Value__,
            __Dyn__,
        > IsProviderFor<TemplateRendererComponent, __Context__, ()> for UseDyn<__Tag__>
        where
            __Context__: HasErrorType,
            __Context__: HasField<__Tag__, Value = __Value__>,
            __Value__: ::core::ops::Deref<Target = __Dyn__>,
            __Dyn__: ?Sized + DynTemplateRenderer<__Context__>,
        {}
        ")
    }
}
