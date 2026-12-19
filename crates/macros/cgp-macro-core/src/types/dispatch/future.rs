use syn::{GenericArgument, PathArguments, ReturnType, Signature, Type, TypeParamBound};

/// The output of an asynchronous method: its declared output for an `async fn`, or `X` for a
/// method that returns `impl Future<Output = X>`; `None` for any other method.
pub fn future_output(signature: &Signature) -> Option<Type> {
    let declared: Type = match &signature.output {
        ReturnType::Default => syn::parse_quote!(()),
        ReturnType::Type(_, ty) => (**ty).clone(),
    };

    if signature.asyncness.is_some() {
        return Some(declared);
    }

    let Type::ImplTrait(impl_trait) = &declared else {
        return None;
    };

    impl_trait.bounds.iter().find_map(|bound| {
        let TypeParamBound::Trait(trait_bound) = bound else {
            return None;
        };
        let segment = trait_bound.path.segments.last()?;
        if segment.ident != "Future" {
            return None;
        }
        let PathArguments::AngleBracketed(arguments) = &segment.arguments else {
            return None;
        };
        arguments.args.iter().find_map(|argument| match argument {
            GenericArgument::AssocType(assoc) if assoc.ident == "Output" => Some(assoc.ty.clone()),
            _ => None,
        })
    })
}
