use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::{Comma, Mut};
use syn::visit::{self, Visit};
use syn::{Attribute, FnArg, Ident, Meta, Pat, PatIdent, PatType, Token, Type};

use crate::functions::parse_field_type_with;
use crate::types::implicits::{
    ArgBinding, ContextRead, FieldRead, ImplicitArgField, ImplicitArgFields, ImplicitSource,
    check_context_reads, find_source, implicit_read, owner_of,
};

/// Takes the `#[implicit]` arguments out of a signature and parses them into fields.
///
/// Postcondition: on `Ok`, `args` holds the arguments without `#[implicit]`, in order, and the
/// result holds the others, in order. Each source was found among the arguments as the signature
/// declared them, so it stands before the argument that reads from it.
pub fn extract_and_parse_implicit_args(
    args: &mut Punctuated<FnArg, Comma>,
) -> syn::Result<ImplicitArgFields> {
    let declared = DeclaredArgs::new(args);

    let mut implicit_args = Vec::new();
    for (position, arg) in declared.args.iter().enumerate() {
        if let Some(attr) = find_implicit_attr(&arg.attrs)? {
            implicit_args.push((position, attr));
        }
    }

    if implicit_args.is_empty() {
        return Ok(ImplicitArgFields::default());
    }

    *args = core::mem::take(args)
        .into_iter()
        .filter(|arg| match arg {
            FnArg::Typed(arg) => !arg.attrs.iter().any(is_implicit_attr),
            FnArg::Receiver(_) => true,
        })
        .collect();

    let receiver = match args.first() {
        Some(FnArg::Receiver(receiver)) => Some(receiver),
        _ => None,
    };

    // Without a receiver, `check_context_reads` rejects a read from the context, whether it is
    // mutable or not, so each argument is parsed as though the context could be borrowed mutably.
    let context_mut = match receiver {
        Some(receiver) => receiver.mutability,
        None => Some(Mut::default()),
    };

    let implicit_args = implicit_args
        .into_iter()
        .map(|(position, attr)| parse_implicit_arg(&context_mut, &declared, position, attr))
        .collect::<syn::Result<Vec<_>>>()?;

    let reads: Vec<ContextRead> = implicit_args
        .iter()
        .map(ImplicitArgField::context_read)
        .collect();
    check_context_reads(receiver.is_some(), &reads).map_err(|error| {
        let at_fault = implicit_args
            .iter()
            .find(|arg| error.concerns(arg.context_read()))
            .map(|arg| &arg.field.field_name);
        syn::Error::new_spanned(at_fault, error.message())
    })?;

    Ok(ImplicitArgFields::new(implicit_args))
}

/// The arguments of a signature after its receiver, as the author declared them.
struct DeclaredArgs {
    args: Vec<PatType>,
    /// The names that each argument binds.
    bindings: Vec<ArgBinding>,
}

impl DeclaredArgs {
    fn new(args: &Punctuated<FnArg, Comma>) -> Self {
        let args: Vec<PatType> = args
            .iter()
            .filter_map(|arg| match arg {
                FnArg::Typed(arg) => Some(arg.clone()),
                FnArg::Receiver(_) => None,
            })
            .collect();
        let bindings = args.iter().map(|arg| arg_binding(&arg.pat)).collect();

        Self { args, bindings }
    }

    /// The source that `in name` gives the argument at `position`.
    fn source(&self, name: Ident, position: usize) -> syn::Result<ImplicitSource> {
        let index = find_source(&name, &self.bindings, position)
            .map_err(|error| syn::Error::new_spanned(&name, error.message(&name)))?;
        let (owner, borrow) = owner_of(&self.args[index].ty)
            .map_err(|error| syn::Error::new_spanned(&name, error.message()))?;

        Ok(ImplicitSource::Argument {
            name,
            owner,
            borrow,
        })
    }
}

/// Parses the `#[implicit]` argument at `position` into a field, where `context_mut` is the `mut`
/// of a context that a read can borrow mutably.
fn parse_implicit_arg(
    context_mut: &Option<Mut>,
    declared: &DeclaredArgs,
    position: usize,
    attr: ImplicitAttr,
) -> syn::Result<ImplicitArgField> {
    let arg = &declared.args[position];

    let Pat::Ident(pat_ident) = &*arg.pat else {
        return Err(syn::Error::new_spanned(&arg.pat, "Expected an identifier"));
    };

    if has_mut_pattern(&arg.pat) {
        return Err(syn::Error::new_spanned(
            &arg.pat,
            "Mutable variables are not allowed in implicit arguments. (Explicitly clone a `&` reference if you want a mutable local copy of the value)",
        ));
    }

    let arg_type = arg.ty.as_ref().clone();

    let source = match attr.source {
        Some(name) => declared.source(name, position)?,
        None => ImplicitSource::Context,
    };

    // A mutable read from a source is parsed like any other, and rejected below with a message of
    // its own.
    let read_mut = match source {
        ImplicitSource::Context => *context_mut,
        ImplicitSource::Argument { .. } => Some(Mut::default()),
    };

    // `parse_field_type` derives the field-access mutability from the reference in
    // the argument type — the outer `&mut` of a `&mut T`/`&mut [T]`, or the inner
    // `&mut` of an `Option<&mut T>` — and rejects a mutable read without a mutable
    // context. The receiver's own mutability never forces a mutable read of
    // an immutably-typed argument.
    let (field_type, field_mode, field_mut) = parse_field_type_with(&arg_type, &read_mut, true)?;

    if field_mut.is_some() && matches!(source, ImplicitSource::Argument { .. }) {
        return Err(syn::Error::new_spanned(
            &arg.ty,
            "an implicit argument cannot read its source mutably; read the field from `self`, or \
             bound the source's type by `HasFieldMut` and read the field in the body",
        ));
    }

    let read = implicit_read(attr.getter, &field_mode, field_mut)
        .map_err(|rejection| syn::Error::new_spanned(&arg.ty, rejection.message()))?;

    Ok(ImplicitArgField {
        source,
        field: FieldRead {
            field_name: pat_ident.ident.clone(),
            field_type,
            field_mut,
            field_mode,
            read,
        },
        arg_type,
    })
}

/// The arguments of an `#[implicit]` attribute; both are `None` for a bare one.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ImplicitAttr {
    /// The getter, as `CloneField` in `#[implicit(CloneField in foo)]`.
    pub getter: Option<Type>,
    /// The argument that the field is read from, or `None` for the context.
    pub source: Option<Ident>,
}

impl Parse for ImplicitAttr {
    /// Parses a getter, a source, or both. The source may be `self`, which
    /// [`parse_implicit_attr`] rejects with a message of its own.
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let getter = if input.peek(Token![in]) {
            None
        } else {
            Some(input.parse()?)
        };

        let source = if input.peek(Token![in]) {
            input.parse::<Token![in]>()?;
            Some(if input.peek(Token![self]) {
                input.call(Ident::parse_any)?
            } else {
                input.parse()?
            })
        } else {
            None
        };

        Ok(Self { getter, source })
    }
}

/// Parses an `#[implicit]` attribute, rejecting a malformed form.
///
/// Postcondition: `Ok(None)` for another attribute, `Ok(Some(_))` for a bare one or a well-formed
/// getter, source, or both, and `Err` with a message for the source `self`, an empty list, a
/// name-value form, or any other list.
pub fn parse_implicit_attr(attr: &Attribute) -> syn::Result<Option<ImplicitAttr>> {
    if !attr.path().is_ident("implicit") {
        return Ok(None);
    }

    let malformed = || {
        syn::Error::new_spanned(
            attr,
            "`#[implicit]` takes nothing, a getter type, a source, or both, as \
             `#[implicit(CloneField)]`, `#[implicit(in foo)]`, or `#[implicit(CloneField in foo)]`",
        )
    };

    let parsed = match &attr.meta {
        Meta::Path(_) => ImplicitAttr::default(),
        Meta::List(list) if !list.tokens.is_empty() => {
            list.parse_args().map_err(|_| malformed())?
        }
        _ => return Err(malformed()),
    };

    match &parsed.source {
        Some(source) if source == "self" => Err(syn::Error::new_spanned(
            source,
            "an implicit argument without a source reads its field from `self`; leave `in self` \
             out",
        )),
        _ => Ok(Some(parsed)),
    }
}

/// The `#[implicit]` attribute among an argument's attributes, rejecting a malformed one. With
/// several, the last getter and the last source count.
fn find_implicit_attr(attrs: &[Attribute]) -> syn::Result<Option<ImplicitAttr>> {
    let mut found: Option<ImplicitAttr> = None;

    for attr in attrs {
        if let Some(parsed) = parse_implicit_attr(attr)? {
            let earlier = found.take().unwrap_or_default();
            found = Some(ImplicitAttr {
                getter: parsed.getter.or(earlier.getter),
                source: parsed.source.or(earlier.source),
            });
        }
    }

    Ok(found)
}

/// The names that an argument's pattern binds.
///
/// Postcondition: `Plain` exactly for `foo` and `mut foo`, whose binding has the argument's type.
fn arg_binding(pat: &Pat) -> ArgBinding {
    if let Pat::Ident(pat_ident) = pat
        && pat_ident.by_ref.is_none()
        && pat_ident.subpat.is_none()
    {
        return ArgBinding::Plain(pat_ident.ident.clone());
    }

    let mut names = PatternNames(Vec::new());
    names.visit_pat(pat);
    ArgBinding::Pattern(names.0)
}

struct PatternNames(Vec<Ident>);

impl<'ast> Visit<'ast> for PatternNames {
    fn visit_pat_ident(&mut self, node: &'ast PatIdent) {
        self.0.push(node.ident.clone());
        visit::visit_pat_ident(self, node);
    }
}

/// Returns whether an attribute is an `#[implicit]` attribute with a well-formed form.
pub fn is_implicit_attr(attr: &Attribute) -> bool {
    if !attr.path().is_ident("implicit") {
        return false;
    }

    match &attr.meta {
        Meta::Path(_) => true,
        Meta::List(list) => !list.tokens.is_empty(),
        _ => false,
    }
}

/// Returns whether a pattern binds a mutable variable.
pub fn has_mut_pattern(pat: &Pat) -> bool {
    let mut checker = MutChecker { has_mut: false };
    checker.visit_pat(pat);
    checker.has_mut
}

struct MutChecker {
    has_mut: bool,
}

impl<'ast> Visit<'ast> for MutChecker {
    fn visit_pat_ident(&mut self, node: &'ast PatIdent) {
        if node.mutability.is_some() {
            self.has_mut = true;
        }
        // Continue walking through the rest of the pattern
        visit::visit_pat_ident(self, node);
    }
}
