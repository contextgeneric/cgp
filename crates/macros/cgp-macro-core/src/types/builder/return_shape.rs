use syn::{Error, GenericArgument, PathArguments, ReturnType, Type};

/// A source function's return type, split into the value a builder step inserts and its wrapper.
#[derive(Clone)]
pub enum ReturnShape {
    /// A plain value, which the step inserts as it is.
    Plain {
        /// The value's type.
        success: Type,
    },
    /// A `Result`, whose success value the step inserts and whose error it returns.
    Fallible {
        /// The success type.
        success: Type,
        /// The error type, boxed since a `Type` is large.
        error: Box<Type>,
        /// The whole `Result` type as the source wrote it, whose path the step keeps.
        result: Box<Type>,
    },
}

impl ReturnShape {
    /// Splits a return type into the value a step inserts and its wrapper.
    ///
    /// Postcondition: `Fallible` exactly when the type is a path whose last segment is `Result`
    /// with two type arguments, whose first is `success` and second `error`; a `Result` with any
    /// other argument count, and a function without a return type, are errors; every other type
    /// is `Plain`.
    pub fn parse(output: &ReturnType) -> syn::Result<Self> {
        let ReturnType::Type(_, ty) = output else {
            return Err(Error::new_spanned(
                output,
                "a builder step needs a return type, the value it inserts into the record",
            ));
        };

        match result_arguments(ty)? {
            Some((success, error)) => Ok(Self::Fallible {
                success,
                error: Box::new(error),
                result: ty.clone(),
            }),
            None => Ok(Self::Plain {
                success: (**ty).clone(),
            }),
        }
    }

    /// The value the step inserts.
    pub fn success(&self) -> &Type {
        match self {
            Self::Plain { success } | Self::Fallible { success, .. } => success,
        }
    }

    /// The same wrapper around a new success type, such as `Self::Output`.
    ///
    /// Postcondition: `success` for `Plain`; for `Fallible`, the source's `Result` type, written
    /// with its own path, whose first type argument is `success` and whose error is unchanged.
    pub fn with_success(&self, success: Type) -> Type {
        match self {
            Self::Plain { .. } => success,
            Self::Fallible { result, .. } => {
                let mut result = (**result).clone();

                if let Type::Path(type_path) = &mut result
                    && let Some(segment) = type_path.path.segments.last_mut()
                    && let PathArguments::AngleBracketed(arguments) = &mut segment.arguments
                    && let Some(first) =
                        arguments
                            .args
                            .iter_mut()
                            .find_map(|argument| match argument {
                                GenericArgument::Type(ty) => Some(ty),
                                _ => None,
                            })
                {
                    *first = success;
                }

                result
            }
        }
    }
}

/// The two type arguments of a type whose last path segment is `Result`, or `None` for any other
/// type.
///
/// Postcondition: `Ok(Some((t, e)))` exactly when `ty` is a path without a qualified self whose
/// last segment is `Result<t, e>`; `Err` when that segment is `Result` with arguments other than
/// two types, such as `anyhow::Result<T>`; `Ok(None)` otherwise.
pub fn result_arguments(ty: &Type) -> syn::Result<Option<(Type, Type)>> {
    let Type::Path(type_path) = ty else {
        return Ok(None);
    };

    if type_path.qself.is_some() {
        return Ok(None);
    }

    let Some(segment) = type_path.path.segments.last() else {
        return Ok(None);
    };

    if segment.ident != "Result" {
        return Ok(None);
    }

    let types: Vec<&Type> = match &segment.arguments {
        PathArguments::AngleBracketed(arguments) => arguments
            .args
            .iter()
            .filter_map(|argument| match argument {
                GenericArgument::Type(ty) => Some(ty),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };

    let argument_count = match &segment.arguments {
        PathArguments::AngleBracketed(arguments) => arguments.args.len(),
        _ => 0,
    };

    match types.as_slice() {
        [success, error] if argument_count == 2 => Ok(Some(((*success).clone(), (*error).clone()))),
        _ => Err(Error::new_spanned(
            ty,
            "a builder step reads a `Result` return type as `Result<T, E>`; write both type \
             arguments, since an alias such as `anyhow::Result<T>` hides the error type",
        )),
    }
}
