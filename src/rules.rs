use crate::apriori::{FastHashMap, FrequentItemset};
use crate::encoder::ItemId;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

// Uses FrequentItemset from apriori module

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AssociationRule {
    pub antecedent: Vec<ItemId>,
    pub consequent: Vec<ItemId>,
    pub support: f64,
    pub confidence: f64,
    pub lift: f64,
    pub support_count: usize,
}

pub fn generate_rules(
    frequent_itemsets: &[FrequentItemset],
    min_confidence: f64,
    num_transactions: usize,
) -> Vec<AssociationRule> {
    if num_transactions == 0 { return Vec::new(); }
    let support_map: FastHashMap<Vec<ItemId>, usize> = frequent_itemsets
        .iter()
        .map(|fi| (fi.items.clone(), fi.support_count))
        .collect();

    let mut itemsets_by_len: Vec<&FrequentItemset> = frequent_itemsets.iter().collect();
    itemsets_by_len.sort_by_key(|fi| fi.items.len());

    itemsets_by_len
        .par_iter()
        .filter(|fi| fi.items.len() >= 2)
        .flat_map(|fi| {
            let items = &fi.items;
            let sup_xy = fi.support_count;
            let k = items.len();
            let mut rules: Vec<AssociationRule> = Vec::new();
            // Iterate all non-empty proper subsets for antecedent sizes 1..k-1
            for antecedent_size in 1..k {
                for antecedent in combinations(items, antecedent_size) {
                    let consequent = difference(items, &antecedent);
                    // support(X)
                    if let Some(&sup_x) = support_map.get(&antecedent) {
                        if let Some(&sup_y) = support_map.get(&consequent) {
                            let conf = (sup_xy as f64) / (sup_x as f64);
                            if conf + f64::EPSILON >= min_confidence {
                                let sup = (sup_xy as f64) / (num_transactions as f64);
                                let lift = conf / ((sup_y as f64) / (num_transactions as f64));
                                rules.push(AssociationRule {
                                    antecedent: antecedent.clone(),
                                    consequent: consequent.clone(),
                                    support: sup,
                                    confidence: conf,
                                    lift,
                                    support_count: sup_xy,
                                });
                            }
                        }
                    }
                }
            }
            rules
        })
        .collect()
}

fn combinations(items: &[ItemId], k: usize) -> Vec<Vec<ItemId>> {
    if k == 0 || k > items.len() { return Vec::new(); }
    let mut idx: Vec<usize> = (0..k).collect();
    let n = items.len();
    let mut out: Vec<Vec<ItemId>> = Vec::new();
    loop {
        let mut subset: Vec<ItemId> = Vec::with_capacity(k);
        for &i in &idx { subset.push(items[i]); }
        out.push(subset);

        let mut i = k;
        while i > 0 {
            i -= 1;
            if idx[i] != i + n - k {
                idx[i] += 1;
                for j in i + 1..k { idx[j] = idx[j - 1] + 1; }
                break;
            }
        }
        if i == 0 && idx[0] == n - k { break; }
        if idx[k - 1] >= n { break; }
    }
    out
}

fn difference(full: &[ItemId], subset: &[ItemId]) -> Vec<ItemId> {
    debug_assert!(is_sorted(full) && is_sorted(subset));
    let mut i = 0;
    let mut j = 0;
    let mut out: Vec<ItemId> = Vec::with_capacity(full.len() - subset.len());
    while i < full.len() {
        if j >= subset.len() || full[i] < subset[j] {
            out.push(full[i]);
            i += 1;
        } else if full[i] == subset[j] {
            i += 1;
            j += 1;
        } else {
            j += 1;
        }
    }
    out
}

fn is_sorted(a: &[ItemId]) -> bool {
    a.windows(2).all(|w| w[0] <= w[1])
}
