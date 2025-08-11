//! Association rule generation from frequent itemsets.
//!
//! Rationale and design notes:
//! - Inputs are the frequent itemsets discovered by Apriori along with the number of
//!   transactions; we compute rules X => Y where X ∪ Y is a frequent itemset.
//! - We prebuild a support lookup map for O(1) access to support counts of any
//!   known frequent subset/superset; this avoids repeated searches.
//! - For each frequent itemset of size k ≥ 2 we enumerate all non-empty proper
//!   antecedents (sizes 1..k-1) and derive the consequent as a set difference.
//! - Confidence is computed as support(X ∪ Y) / support(X). Lift is
//!   confidence / support(Y). We compare with an epsilon to be robust to tiny
//!   floating-point rounding differences.
//! - Parallelism: itemsets are processed in parallel and each itemset accumulates
//!   its rules locally, then we flatten the results. Helpers are allocation-light
//!   and assume inputs are sorted for deterministic outcomes.
use crate::apriori::{FastHashMap, FrequentItemset};
use crate::encoder::ItemId;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

// Uses FrequentItemset from apriori module

#[derive(Clone, Debug, Serialize, Deserialize)]
/// An association rule X => Y with standard interestingness measures.
///
/// Assumptions:
/// - `antecedent` and `consequent` contain disjoint, sorted `ItemId`s.
/// - `support` and `support_count` correspond to X ∪ Y (the rule body and head together).
///
/// Fields:
/// - `antecedent`: Left-hand side (X) of the rule, sorted.
/// - `consequent`: Right-hand side (Y) of the rule, sorted.
/// - `support`: Support of X ∪ Y as a fraction in [0, 1].
/// - `confidence`: Confidence = support(X ∪ Y) / support(X).
/// - `lift`: Lift = confidence / support(Y). Lift > 1 suggests positive association.
/// - `support_count`: Absolute support count of X ∪ Y (number of transactions containing both).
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
    // Degenerate case: no transactions => no rules.
    if num_transactions == 0 {
        return Vec::new();
    }
    // Build a fast lookup from itemset -> absolute support for all frequent itemsets.
    // This allows O(1) retrieval of support(X) and support(Y) during rule evaluation.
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
            // Enumerate all non-empty proper antecedents with sizes 1..k-1.
            // Consequent is derived as the set difference (items \ antecedent).
            for antecedent_size in 1..k {
                for antecedent in combinations(items, antecedent_size) {
                    let consequent = difference(items, &antecedent);
                    // Retrieve supports for X and Y only if both are frequent.
                    if let Some(&sup_x) = support_map.get(&antecedent)
                        && let Some(&sup_y) = support_map.get(&consequent)
                    {
                        let conf = (sup_xy as f64) / (sup_x as f64);
                        // Use an epsilon in the comparison to mitigate rounding error.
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
            rules
        })
        .collect()
}

/// Generate all k-combinations from a sorted slice without recursion.
///
/// Implementation uses an index vector advanced in lexicographic order. This is
/// cache-friendly and avoids the overhead of recursive calls. Input is assumed
/// to be sorted to guarantee deterministic ordering of combinations.
fn combinations(items: &[ItemId], k: usize) -> Vec<Vec<ItemId>> {
    if k == 0 || k > items.len() {
        return Vec::new();
    }
    let n = items.len();
    let mut idx: Vec<usize> = (0..k).collect();
    let mut out: Vec<Vec<ItemId>> = Vec::new();
    loop {
        let mut subset: Vec<ItemId> = Vec::with_capacity(k);
        for &i in &idx {
            subset.push(items[i]);
        }
        out.push(subset);

        // Find rightmost index that can be incremented (lexicographic next).
        let mut i = k;
        while i > 0 && idx[i - 1] == (i - 1) + n - k {
            i -= 1;
        }
        if i == 0 {
            break;
        }

        // Increment that index and reset the suffix to restore increasing order.
        idx[i - 1] += 1;
        for j in i..k {
            idx[j] = idx[j - 1] + 1;
        }
    }
    out
}

/// Compute set difference `full \\ subset` for sorted, deduplicated inputs.
///
/// Two-pointer merge-style traversal yields O(|full| + |subset|) time with no
/// extra allocations beyond the result buffer. Panics are avoided; a debug
/// assertion checks the sorted precondition in debug builds.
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

/// Returns true iff the slice is non-decreasing. Used to guard assumptions
/// required by `difference` for linear-time behavior.
fn is_sorted(a: &[ItemId]) -> bool {
    a.windows(2).all(|w| w[0] <= w[1])
}
