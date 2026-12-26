//! The test of `find_source`, which finds the argument that `#[implicit(in foo)]` names.

use cgp_macro_core::types::implicits::{ArgBinding, FindSourceError, find_source};
use syn::{Ident, parse_quote};

/// The result that the postcondition gives, from the positions that bind the name.
fn expected(
    name: &Ident,
    bindings: &[ArgBinding],
    position: usize,
) -> Result<usize, FindSourceError> {
    let plain = ArgBinding::Plain(name.clone());
    let positions: Vec<usize> = (0..bindings.len())
        .filter(|index| match &bindings[*index] {
            ArgBinding::Plain(ident) => ident == name,
            ArgBinding::Pattern(idents) => idents.iter().any(|ident| ident == name),
        })
        .collect();

    let nearest_earlier = positions.iter().copied().filter(|i| *i < position).max();
    match nearest_earlier {
        Some(index) if bindings[index] == plain => Ok(index),
        Some(_) => Err(FindSourceError::InPattern),
        None if positions.iter().any(|i| *i > position) => Err(FindSourceError::Later),
        None if positions.contains(&position) => Err(FindSourceError::Itself),
        None => Err(FindSourceError::Unknown),
    }
}

// Property: the postcondition of find_source, for every list of up to three bindings from
//   {plain `foo`, plain `other`, a pattern with `foo` and `other`}, every position in it, and the
//   name `foo`.
#[test]
fn find_source_gives_the_nearest_earlier_binding() {
    let name: Ident = parse_quote!(foo);
    let other: Ident = parse_quote!(other);
    let alphabet = [
        ArgBinding::Plain(name.clone()),
        ArgBinding::Plain(other.clone()),
        ArgBinding::Pattern(vec![other, name.clone()]),
    ];

    let mut lists: Vec<Vec<ArgBinding>> = vec![Vec::new()];
    for _ in 0..3 {
        lists = lists
            .iter()
            .flat_map(|list| {
                alphabet
                    .iter()
                    .map(|binding| [list.as_slice(), std::slice::from_ref(binding)].concat())
            })
            .collect();

        for bindings in &lists {
            for position in 0..bindings.len() {
                assert_eq!(
                    find_source(&name, bindings, position),
                    expected(&name, bindings, position),
                    "the source `foo` of the argument at {position} in {bindings:?}",
                );
            }
        }
    }
}
