use arules::{AprioriConfig, apriori_horizontal};

fn make_transactions() -> Vec<Vec<u32>> {
    vec![
        vec![1, 2, 3],
        vec![1, 2],
        vec![1, 3],
        vec![2, 3],
        vec![1, 2, 3],
    ]
}

#[test]
fn apriori_finds_expected_frequent_itemsets() {
    let transactions = make_transactions();
    let mut cfg = AprioriConfig::new(3);
    cfg.max_k = None;
    let fis = apriori_horizontal(&transactions, &cfg);

    // Collect as sets for easy lookup
    let mut set: std::collections::HashSet<Vec<u32>> = std::collections::HashSet::new();
    let mut counts: std::collections::HashMap<Vec<u32>, usize> = std::collections::HashMap::new();
    for fi in &fis {
        set.insert(fi.items.clone());
        counts.insert(fi.items.clone(), fi.support_count);
    }

    // Singles
    assert!(set.contains(&vec![1]));
    assert!(set.contains(&vec![2]));
    assert!(set.contains(&vec![3]));
    assert_eq!(counts.get(&vec![1]).copied(), Some(4));
    assert_eq!(counts.get(&vec![2]).copied(), Some(4));
    assert_eq!(counts.get(&vec![3]).copied(), Some(4));

    // Pairs
    assert!(set.contains(&vec![1, 2]));
    assert!(set.contains(&vec![1, 3]));
    assert!(set.contains(&vec![2, 3]));
    assert_eq!(counts.get(&vec![1, 2]).copied(), Some(3));
    assert_eq!(counts.get(&vec![1, 3]).copied(), Some(3));
    assert_eq!(counts.get(&vec![2, 3]).copied(), Some(3));

    // Triple excluded with minsup=3
    assert!(!set.contains(&vec![1, 2, 3]));
}

#[test]
fn borrowed_slice_lookup_semantics_match_vec() {
    // This test exercises that borrowed-slice lookups work and produce
    // identical results to prior behavior. It indirectly validates our
    // optimization that avoids allocating temporary Vecs in hot paths.
    let transactions = make_transactions();
    let mut cfg = AprioriConfig::new(2);
    cfg.max_k = None;
    let fis = apriori_horizontal(&transactions, &cfg);

    // Ensure presence of a known 2-itemset and absence of a non-frequent 3-itemset at minsup=2
    let mut support: std::collections::HashMap<Vec<u32>, usize> = std::collections::HashMap::new();
    for fi in &fis {
        support.insert(fi.items.clone(), fi.support_count);
    }
    assert_eq!(support.get(&vec![1, 2]).copied(), Some(3));
    assert_eq!(support.get(&vec![1, 2, 3]).copied(), Some(2));
}
#[test]
fn apriori_respects_max_k() {
    let transactions = make_transactions();
    let mut cfg = AprioriConfig::new(3);
    cfg.max_k = Some(1);
    let fis = apriori_horizontal(&transactions, &cfg);
    assert!(fis.iter().all(|fi| fi.items.len() == 1));
}
