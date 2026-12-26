//! The test of `group_by_owner`, which decides the order of the implicit arguments' predicates and
//! keeps each distinct one once.

use cgp_macro_core::types::getter::FieldMode;
use cgp_macro_core::types::implicits::{FieldRead, ImplicitBound, ImplicitRead, group_by_owner};
use syn::{Type, parse_quote};

fn bound(owner: Type, field_name: &str) -> ImplicitBound {
    ImplicitBound {
        owner,
        field: FieldRead {
            field_name: syn::parse_str(field_name).unwrap(),
            field_type: parse_quote!(u32),
            field_mut: None,
            field_mode: FieldMode::Reference,
            read: ImplicitRead::Field,
        },
    }
}

/// Every list of at most `max_len` items of `alphabet`.
fn lists_up_to<T: Clone>(alphabet: &[T], max_len: usize) -> Vec<Vec<T>> {
    let mut lists = vec![Vec::new()];
    let mut longest = lists.clone();

    for _ in 0..max_len {
        longest = longest
            .iter()
            .flat_map(|list| {
                alphabet.iter().map(move |item| {
                    let mut longer = list.clone();
                    longer.push(item.clone());
                    longer
                })
            })
            .collect();
        lists.extend(longest.clone());
    }

    lists
}

// Property: the postcondition of group_by_owner, for every list of up to four bounds from
//   {`a` on Self, `a` on Foo, `b` on Foo, `a` on Bar}. Two owners beside `Self` show their order,
//   and two fields of `Foo` show the order in a group.
#[test]
fn group_by_owner_keeps_each_distinct_bound_once_in_order() {
    let context: Type = parse_quote!(Self);
    let alphabet = [
        bound(context.clone(), "a"),
        bound(parse_quote!(Foo), "a"),
        bound(parse_quote!(Foo), "b"),
        bound(parse_quote!(Bar), "a"),
    ];

    for bounds in lists_up_to(&alphabet, 4) {
        let groups = group_by_owner(&bounds);
        let kept: Vec<ImplicitBound> = groups
            .iter()
            .flat_map(|group| {
                group.fields.iter().map(|field| ImplicitBound {
                    owner: group.owner.clone(),
                    field: field.clone(),
                })
            })
            .collect();
        let first_use = |kept: &ImplicitBound| bounds.iter().position(|bound| bound == kept);

        for bound in &alphabet {
            assert_eq!(
                kept.iter().filter(|kept| *kept == bound).count(),
                usize::from(bounds.contains(bound)),
                "{bound:?} is kept once exactly when it is in {bounds:?}",
            );
        }
        assert!(
            kept.iter().all(|kept| alphabet.contains(kept)),
            "only bounds of the input are kept for {bounds:?}, got {kept:?}",
        );

        let owners: Vec<&Type> = groups.iter().map(|group| &group.owner).collect();
        for (index, owner) in owners.iter().enumerate() {
            assert!(
                !owners[..index].contains(owner),
                "one group for each owner of {bounds:?}, got {owners:?}",
            );
        }
        assert!(
            owners.iter().skip(1).all(|owner| **owner != context),
            "`Self` comes first for {bounds:?}, got {owners:?}",
        );

        let first_owner_use = |owner: &Type| bounds.iter().position(|bound| bound.owner == *owner);
        let others: Vec<_> = owners
            .iter()
            .filter(|owner| ***owner != context)
            .map(|owner| first_owner_use(owner))
            .collect();
        assert!(
            others.is_sorted(),
            "the other owners keep the order of {bounds:?}, got {owners:?}",
        );

        for group in &groups {
            let uses: Vec<_> = kept
                .iter()
                .filter(|kept| kept.owner == group.owner)
                .map(first_use)
                .collect();
            assert!(
                uses.is_sorted(),
                "the fields of a group keep the order of {bounds:?}, got {group:?}",
            );
        }
    }
}
