use std::collections::BTreeMap;
use zixcel_graph::revision::{IdentityError, RevisionId, RevisionIntent};

#[test]
fn identity_uses_the_exact_intent_and_canonical_parents() {
    let no_dependencies = BTreeMap::new();
    let mut intent = RevisionIntent {
        space: "source",
        operation: "initial",
        base: None,
        merge_parents: &[],
        dependencies: &no_dependencies,
        canonical_changes: b"payload",
    };
    let genesis = intent.identify().unwrap();
    assert_eq!(genesis.to_string().parse::<RevisionId>(), Ok(genesis));
    assert_eq!(
        "FF".repeat(32).parse::<RevisionId>(),
        Err(IdentityError::Encoding)
    );

    intent.base = Some(genesis);
    intent.operation = "branch-A";
    let first = intent.identify().unwrap();
    intent.operation = "branch-B";
    let second = intent.identify().unwrap();
    assert_ne!(first, second);

    let insertion_order = [first, second];
    let reverse_order = [second, first];
    intent.merge_parents = &insertion_order;
    let merge = intent.identify().unwrap();
    intent.merge_parents = &reverse_order;
    assert_eq!(intent.identify(), Ok(merge));

    let dependencies = BTreeMap::from([(String::from("external"), None)]);
    intent.dependencies = &dependencies;
    let with_dependency = intent.identify().unwrap();
    assert_ne!(with_dependency, merge);

    let dependencies = BTreeMap::from([(String::from("external"), Some(first))]);
    intent.dependencies = &dependencies;
    assert_ne!(intent.identify().unwrap(), with_dependency);
    let repeats_first_parent = [genesis];
    intent.merge_parents = &repeats_first_parent;
    assert_eq!(intent.identify(), Err(IdentityError::Parents));
}
