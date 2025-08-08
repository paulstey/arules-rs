use arules::{AprioriConfig, apriori_horizontal, generate_rules};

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
fn generates_expected_rules_with_threshold() {
    let transactions = make_transactions();
    let mut cfg = AprioriConfig::new(2);
    cfg.max_k = None;
    let fis = apriori_horizontal(&transactions, &cfg);

    let rules = generate_rules(&fis, 2.0 / 3.0, transactions.len());

    // Helper to find a rule by antecedent and consequent
    let has_rule = |ant: &[u32], con: &[u32]| -> bool {
        rules
            .iter()
            .any(|r| r.antecedent == ant && r.consequent == con)
    };

    // From pairs -> single (requires presence of triple FI)
    assert!(has_rule(&[1, 2], &[3]));
    assert!(has_rule(&[1, 3], &[2]));
    assert!(has_rule(&[2, 3], &[1]));

    // Single -> single
    assert!(has_rule(&[1], &[2])); // 3/4 = 0.75
    assert!(has_rule(&[2], &[1])); // 3/4 = 0.75
    assert!(has_rule(&[3], &[1])); // 3/4 = 0.75

    // Negative: single -> pair should not meet 0.75 (2/4 = 0.5)
    assert!(!has_rule(&[1], &[2, 3]));

    // Check a couple of metrics precisely
    let r = rules
        .iter()
        .find(|r| r.antecedent == vec![1, 2] && r.consequent == vec![3])
        .unwrap();
    assert_eq!(r.support_count, 2);
    assert!((r.support - 0.4).abs() < 1e-12);
    assert!((r.confidence - (2.0 / 3.0)).abs() < 1e-12);
    assert!((r.lift - ((2.0 / 3.0) / 0.8)).abs() < 1e-12);
}

#[test]
fn rules_absent_when_triples_not_mined() {
    let transactions = make_transactions();
    let mut cfg = AprioriConfig::new(2);
    cfg.max_k = Some(2); // Do not mine triples
    let fis = apriori_horizontal(&transactions, &cfg);

    let rules = generate_rules(&fis, 2.0 / 3.0, transactions.len());

    // Without triple FI, pair->single rules should not appear
    assert!(
        !rules
            .iter()
            .any(|r| r.antecedent == vec![1, 2] && r.consequent == vec![3])
    );

    // But single->single rules still appear
    assert!(
        rules
            .iter()
            .any(|r| r.antecedent == vec![1] && r.consequent == vec![2])
    );
}
