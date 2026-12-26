use syn::Ident;

/// The names that one argument binds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ArgBinding {
    /// A plain name, as `foo: &Foo` or `mut foo: Foo`.
    Plain(Ident),
    /// The names inside a pattern, as `(foo, x)`; empty for `_`.
    Pattern(Vec<Ident>),
}

impl ArgBinding {
    /// Whether the argument binds `name`.
    fn binds(&self, name: &Ident) -> bool {
        match self {
            ArgBinding::Plain(ident) => ident == name,
            ArgBinding::Pattern(idents) => idents.contains(name),
        }
    }
}

/// Why no argument can be the source that `in foo` names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FindSourceError {
    /// No argument has the name.
    Unknown,
    /// The argument names itself.
    Itself,
    /// The argument with the name stands after the one that reads from it.
    Later,
    /// The name is bound inside a pattern.
    InPattern,
}

impl FindSourceError {
    /// The user-facing message for this error, spanned on the source's name in the attribute.
    pub fn message(self, name: &Ident) -> String {
        match self {
            FindSourceError::Unknown => format!(
                "`#[implicit(in {name})]` reads from an earlier argument, but no argument is named \
                 `{name}`"
            ),
            FindSourceError::Itself => format!(
                "the implicit argument `{name}` cannot be its own source; name an earlier \
                 argument, or write `#[implicit]` to read the field from `self`"
            ),
            FindSourceError::Later => format!(
                "the source `{name}` stands after the argument that reads from it; move `{name}` \
                 before that argument"
            ),
            FindSourceError::InPattern => format!(
                "the source `{name}` is bound inside a pattern, so its type is not written; bind \
                 the whole argument to a name, and read from that name"
            ),
        }
    }
}

/// The index of the argument that `in name` means for the argument at `position`.
///
/// Precondition: `position < bindings.len()`.
/// Postcondition: with `i` the greatest index below `position` whose binding has `name`, the result
/// is `Ok(i)` when that binding is plain, and `InPattern` when it is not. Without such an index, it
/// is `Later` when a binding after `position` has the name, else `Itself` when the one at
/// `position` has it, else `Unknown`.
pub fn find_source(
    name: &Ident,
    bindings: &[ArgBinding],
    position: usize,
) -> Result<usize, FindSourceError> {
    let (earlier, rest) = bindings.split_at(position);

    match earlier.iter().rposition(|binding| binding.binds(name)) {
        Some(index) => match &earlier[index] {
            ArgBinding::Plain(_) => Ok(index),
            ArgBinding::Pattern(_) => Err(FindSourceError::InPattern),
        },
        None if rest.iter().skip(1).any(|binding| binding.binds(name)) => {
            Err(FindSourceError::Later)
        }
        None if rest.iter().take(1).any(|binding| binding.binds(name)) => {
            Err(FindSourceError::Itself)
        }
        None => Err(FindSourceError::Unknown),
    }
}
