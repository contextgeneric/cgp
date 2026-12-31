use proc_macro2::Span;
use quote::{format_ident, quote};
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{
    Attribute, Block, Error, Expr, FnArg, Generics, Ident, Item, Pat, PatIdent, PatType, Signature,
    Type, TypeParamBound, Visibility, WherePredicate, parse_quote,
};

use crate::exports::{
    BuildField, CanBuildFrom, HasBuilder, IsFieldBuilderStep, IsRecordBuilderStep,
};
use crate::names::pascal_case_ident;
use crate::parse_internal;
use crate::types::attributes::{
    BuilderAttribute, BuilderTarget, FunctionAttributes, UseTypeAttributes,
};
use crate::types::blanket_trait::{AssocType, BlanketTraitBuilder, LoweredMethod};
use crate::types::builder::ReturnShape;

/// How a source function takes the context, which decides how its builder step calls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceReceiver {
    /// `&self`: the step calls the source with `&__context__`.
    Shared,
    /// `&mut self`: the step binds `let mut __context__` and calls with `&mut __context__`.
    Exclusive,
    /// Without a receiver: the step is an initializer, which calls the source without a context.
    /// It starts the build from `HasBuilder::builder()`.
    Initializer,
}

/// A builder step's signature and its call of the source function.
pub struct StepCall {
    /// The builder method's signature, whose return type is still the source's.
    pub sig: Signature,
    /// How the source takes the context.
    pub receiver: SourceReceiver,
    /// The call of the source through its trait, without `.await`.
    pub call: Expr,
}

/// Derives a builder step's signature and its call of the source function `source` of the
/// trait `source_trait`.
///
/// Postcondition: on `Ok`, `sig` is `source` renamed to `method`. Its receiver is a by-value `self`
/// in place of `&self` or `&mut self`, and absent for an initializer. Its explicit arguments keep
/// their types and take the names `__arg0__`, `__arg1__`, and so on, in order. `call` is
/// `<__Context__ as source_trait>::source_name(context, __arg0__, ...)`, with `&__context__` as
/// `context` for `Shared`, `&mut __context__` for `Exclusive`, and none for `Initializer`. `Err`
/// when the source takes `self` by value or a typed receiver such as `self: Box<Self>`, and when
/// `method` is the source's own name.
pub fn builder_signature_and_call(
    source: &Signature,
    method: &Ident,
    source_trait: &Type,
) -> syn::Result<StepCall> {
    let source_ident = &source.ident;

    if method == source_ident {
        return Err(Error::new_spanned(
            method,
            format!(
                "the builder method `{method}` takes the name of its source function, which would \
                 make a call to `{method}` ambiguous; name the builder method differently, as in \
                 `build_{method}`"
            ),
        ));
    }

    let receiver = match source.receiver() {
        None => SourceReceiver::Initializer,
        Some(receiver) if receiver.colon_token.is_some() => {
            return Err(Error::new_spanned(
                receiver,
                "a builder step's source takes `&self`, `&mut self`, or no receiver; a typed \
                 receiver such as `self: Box<Self>` is not supported",
            ));
        }
        Some(receiver) => match &receiver.reference {
            Some(_) if receiver.mutability.is_some() => SourceReceiver::Exclusive,
            Some(_) => SourceReceiver::Shared,
            None => {
                return Err(Error::new_spanned(
                    receiver,
                    "a builder step's source takes `&self` or `&mut self`, since a source that \
                     takes `self` would consume the partial record before the step inserts its \
                     value",
                ));
            }
        },
    };

    let mut inputs: Punctuated<FnArg, Comma> = Punctuated::new();
    let mut call_args: Vec<Expr> = Vec::new();

    match receiver {
        SourceReceiver::Shared => call_args.push(parse_internal!(&__context__)),
        SourceReceiver::Exclusive => call_args.push(parse_internal!(&mut __context__)),
        SourceReceiver::Initializer => {}
    }

    if receiver != SourceReceiver::Initializer {
        inputs.push(parse_internal!(self));
    }

    let typed_args = source.inputs.iter().filter_map(|input| match input {
        FnArg::Typed(arg) => Some(arg),
        FnArg::Receiver(_) => None,
    });

    for (index, arg) in typed_args.enumerate() {
        let arg_ident = format_ident!("__arg{}__", index);

        inputs.push(FnArg::Typed(PatType {
            attrs: Vec::new(),
            pat: Box::new(Pat::Ident(PatIdent {
                attrs: Vec::new(),
                by_ref: None,
                mutability: None,
                ident: arg_ident.clone(),
                subpat: None,
            })),
            colon_token: arg.colon_token,
            ty: arg.ty.clone(),
        }));

        call_args.push(parse_internal!(#arg_ident));
    }

    let mut sig = source.clone();
    sig.ident = method.clone();
    sig.inputs = inputs;

    let call: Expr = parse_internal! {
        <__Context__ as #source_trait>::#source_ident(#(#call_args),*)
    };

    Ok(StepCall {
        sig,
        receiver,
        call,
    })
}

/// The inputs of one builder step's trait and impl, from its source function.
pub struct BuilderStepSource<'a> {
    /// The `#[builder]` attribute.
    pub builder: &'a BuilderAttribute,
    /// The source function's signature, without its `#[implicit]` arguments.
    pub source_sig: &'a Signature,
    /// The source function's trait, with its generics, such as `LoadConfig` or `CacheSetup`.
    pub source_trait: Type,
    /// The generics that the source's trait and the step's trait share.
    pub generics: &'a Generics,
    /// The source's visibility, which the step's trait takes.
    pub vis: &'a Visibility,
    /// The source's `#[use_type]` imports, which the step's trait takes.
    pub use_type: &'a UseTypeAttributes,
    /// The `#[extend_where]` predicates of the source's trait, which the step's trait and impl
    /// repeat, since a bound on the source's trait implies none that is not on `Self`.
    pub extend_where: &'a [WherePredicate],
    /// The source's attributes that pass through, such as `#[async_trait]` and `#[cfg]`, without
    /// its documentation.
    pub passthrough_attrs: Vec<Attribute>,
    /// The step trait's supertraits, such as the module trait when the signature names a module
    /// type through it; empty for a `#[cgp_fn]` source.
    pub supertraits: Vec<TypeParamBound>,
}

/// Generates a builder step's trait and its blanket impl.
///
/// The trait takes the method's name in PascalCase and declares `type Output`, the partial record
/// after the step, and the method. Its supertraits are the ones in `step.supertraits`, such as a
/// module step's module trait, then the step's marker: `IsFieldBuilderStep<field>` for a field step
/// and `IsRecordBuilderStep<success>` for a record step, initializers included. The impl requires
/// the source trait and the insertion: for a field step
/// `BuildField<field, Value = success, Output = __Output__>`, for a record step
/// `CanBuildFrom<success, Output = __Output__>`, each on the context, or for an initializer on
/// `<__Context__ as HasBuilder>::Builder` beside `__Context__: HasBuilder`. Both have the
/// predicates of `step.extend_where`.
pub fn to_builder_items(step: &BuilderStepSource) -> syn::Result<Vec<Item>> {
    let builder = step.builder;
    let method = &builder.method;
    let trait_ident = pascal_case_ident(method, "give the step's method another name")?;

    let shape = ReturnShape::parse(&step.source_sig.output)?;
    let success = shape.success();

    let StepCall {
        mut sig,
        receiver,
        call,
    } = builder_signature_and_call(step.source_sig, method, &step.source_trait)?;

    let output_type = shape.with_success(parse_internal!(Self::Output));
    sig.output = parse_internal!(-> #output_type);
    let call = if sig.asyncness.is_some() {
        quote!(#call.await)
    } else {
        quote!(#call)
    };

    let insert_target: Type = match receiver {
        SourceReceiver::Initializer => parse_internal!(<__Context__ as #HasBuilder>::Builder),
        SourceReceiver::Shared | SourceReceiver::Exclusive => parse_internal!(__Context__),
    };

    let (insert_bound, insert_call): (TypeParamBound, Expr) = match &builder.target {
        BuilderTarget::Field(field) => (
            parse_internal!(#BuildField<#field, Value = #success, Output = __Output__>),
            parse_internal! {
                <#insert_target as #BuildField<#field>>::build_field(
                    __context__,
                    ::core::marker::PhantomData,
                    __value__,
                )
            },
        ),
        BuilderTarget::Record => (
            parse_internal!(#CanBuildFrom<#success, Output = __Output__>),
            parse_internal! {
                <#insert_target as #CanBuildFrom<#success>>::build_from(__context__, __value__)
            },
        ),
    };

    let marker: TypeParamBound = match &builder.target {
        BuilderTarget::Field(field) => parse_internal!(#IsFieldBuilderStep<#field>),
        BuilderTarget::Record => parse_internal!(#IsRecordBuilderStep<#success>),
    };
    let mut supertraits = step.supertraits.clone();
    supertraits.push(marker);

    let bind_context = match receiver {
        SourceReceiver::Shared => quote!(let __context__ = self;),
        SourceReceiver::Exclusive => quote!(let mut __context__ = self;),
        SourceReceiver::Initializer => quote!(),
    };

    let start_build = match receiver {
        SourceReceiver::Initializer => {
            quote!(let __context__ = <__Context__ as #HasBuilder>::builder();)
        }
        SourceReceiver::Shared | SourceReceiver::Exclusive => quote!(),
    };

    let value = match &shape {
        ReturnShape::Fallible { .. } => quote!(#call?),
        ReturnShape::Plain { .. } => call,
    };

    let result = match &shape {
        ReturnShape::Fallible { .. } => quote!(::core::result::Result::Ok(#insert_call)),
        ReturnShape::Plain { .. } => quote!(#insert_call),
    };

    let block: Block = parse_internal!({
        #bind_context
        let __value__ = #value;
        #start_build
        #result
    });

    let mut extra_predicates: Vec<WherePredicate> = Vec::new();
    let source_trait = &step.source_trait;
    match receiver {
        SourceReceiver::Initializer => {
            extra_predicates.push(parse_internal!(__Context__: #source_trait + #HasBuilder));
        }
        SourceReceiver::Shared | SourceReceiver::Exclusive => {
            extra_predicates.push(parse_internal!(__Context__: #source_trait));
        }
    }
    extra_predicates.push(parse_internal!(#insert_target: #insert_bound));

    let mut attributes = FunctionAttributes {
        use_type: step.use_type.clone(),
        extend_where: step.extend_where.to_vec(),
        ..FunctionAttributes::default()
    };
    attributes.impl_generics.push(parse_internal!(__Output__));

    let source_ident = &step.source_sig.ident;
    let method_doc = format!("Runs `{source_ident}` and inserts its value into the record.");
    let trait_doc =
        format!("The builder step `{method}`, which inserts the value of `{source_ident}`.");

    let mut trait_attrs = step.passthrough_attrs.clone();
    trait_attrs.push(parse_quote!(#[doc = #trait_doc]));

    let builder_trait = BlanketTraitBuilder {
        ident: &trait_ident,
        vis: step.vis,
        generics: step.generics,
        attributes: &attributes,
        trait_attrs,
        impl_attrs: step.passthrough_attrs.clone(),
        supertraits,
        methods: vec![LoweredMethod {
            trait_attrs: vec![parse_quote!(#[doc = #method_doc])],
            impl_attrs: Vec::new(),
            sig,
            block,
        }],
        assoc_types: vec![AssocType {
            attrs: vec![parse_quote!(#[doc = "The partial record after this step."])],
            ident: Ident::new("Output", Span::call_site()),
            generics: Generics::default(),
            bounds: Punctuated::new(),
            value: parse_internal!(__Output__),
        }],
        error_bounds: &[],
        log_bounds: &[],
        implicit_bounds: &[],
        extra_predicates,
    };

    Ok(vec![
        builder_trait.to_item_trait()?.into(),
        builder_trait.to_item_impl()?.into(),
    ])
}
