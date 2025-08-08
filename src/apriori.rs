use rayon::prelude::*;
use smallvec::SmallVec;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use crate::encoder::ItemId;

pub type FastHashMap<K, V> = HashMap<K, V, ahash::RandomState>;
pub type FastHashSet<K> = HashSet<K, ahash::RandomState>;

#[derive(Clone, Debug)]
pub struct AprioriConfig {
    pub min_support_count: usize,
    pub max_k: Option<usize>,
    pub chunk_size: usize,
}

impl AprioriConfig {
    pub fn new(min_support_count: usize) -> Self {
        Self { min_support_count, max_k: None, chunk_size: 2048 }
    }
}

#[derive(Clone, Debug)]
pub struct FrequentItemset {
    pub items: Vec<ItemId>,
    pub support_count: usize,
}

pub fn apriori_horizontal(transactions: &[Vec<ItemId>], config: &AprioriConfig) -> Vec<FrequentItemset> {
    if transactions.is_empty() {
        return Vec::new();
    }

    // Preprocess transactions: sort and dedup items per transaction for deterministic behavior
    let preprocessed: Vec<Vec<ItemId>> = transactions
        .par_iter()
        .map(|t| {
            let mut v = t.clone();
            v.sort_unstable();
            v.dedup();
            v
        })
        .collect();

    // L1 counting
    let l1_counts = count_l1(&preprocessed);
    let mut frequent_levels: Vec<Vec<FrequentItemset>> = Vec::new();

    let mut l1: Vec<FrequentItemset> = l1_counts
        .into_iter()
        .filter_map(|(item, count)| {
            if count >= config.min_support_count {
                Some(FrequentItemset { items: vec![item], support_count: count })
            } else {
                None
            }
        })
        .collect();
    l1.sort_by(itemset_cmp);

    if l1.is_empty() {
        return Vec::new();
    }

    frequent_levels.push(l1);

    let mut k: usize = 2;
    loop {
        if let Some(max_k) = config.max_k {
            if k > max_k { break; }
        }

        let prev_level = frequent_levels.last().unwrap();
        let prev_itemsets: Vec<Vec<ItemId>> = prev_level.iter().map(|fi| fi.items.clone()).collect();
        let candidate_itemsets = generate_candidates(&prev_itemsets);
        if candidate_itemsets.is_empty() { break; }

        let candidate_set: FastHashSet<Vec<ItemId>> = candidate_itemsets.iter().cloned().collect();

        let counts = count_candidates(&preprocessed, &candidate_itemsets, &candidate_set, config.chunk_size);
        let mut level_k: Vec<FrequentItemset> = counts
            .into_iter()
            .filter_map(|(items, count)| {
                if count >= config.min_support_count { Some(FrequentItemset { items, support_count: count }) } else { None }
            })
            .collect();

        if level_k.is_empty() { break; }
        level_k.sort_by(itemset_cmp);
        frequent_levels.push(level_k);
        k += 1;
    }

    // Flatten levels
    frequent_levels.into_iter().flatten().collect()
}

fn itemset_cmp(a: &FrequentItemset, b: &FrequentItemset) -> Ordering {
    lex_cmp(&a.items, &b.items)
}

fn lex_cmp(a: &Vec<ItemId>, b: &Vec<ItemId>) -> Ordering {
    let n = a.len().min(b.len());
    for i in 0..n {
        match a[i].cmp(&b[i]) {
            Ordering::Equal => continue,
            non_eq => return non_eq,
        }
    }
    a.len().cmp(&b.len())
}

fn count_l1(transactions: &[Vec<ItemId>]) -> FastHashMap<ItemId, usize> {
    let per_chunk: Vec<FastHashMap<ItemId, usize>> = transactions
        .par_chunks(4096)
        .map(|chunk| {
            let mut local: FastHashMap<ItemId, usize> = FastHashMap::default();
            for t in chunk {
                for &item in t.iter() {
                    *local.entry(item).or_insert(0) += 1;
                }
            }
            local
        })
        .collect();

    per_chunk.into_iter().fold(FastHashMap::default(), |mut acc, m| {
        for (k, v) in m {
            *acc.entry(k).or_insert(0) += v;
        }
        acc
    })
}

fn generate_candidates(prev_itemsets: &[Vec<ItemId>]) -> Vec<Vec<ItemId>> {
    if prev_itemsets.is_empty() { return Vec::new(); }
    let k = prev_itemsets[0].len() + 1;

    let prev_set: FastHashSet<Vec<ItemId>> = prev_itemsets.iter().cloned().collect();

    let mut candidates: Vec<Vec<ItemId>> = Vec::new();
    for i in 0..prev_itemsets.len() {
        for j in (i + 1)..prev_itemsets.len() {
            let a = &prev_itemsets[i];
            let b = &prev_itemsets[j];
            if a.len() != b.len() { continue; }
            if a[..a.len() - 1] == b[..b.len() - 1] && a[a.len() - 1] < b[b.len() - 1] {
                let mut candidate = a.clone();
                candidate.push(b[b.len() - 1]);
                if all_subsets_frequent(&candidate, &prev_set) {
                    candidates.push(candidate);
                }
            } else {
                break;
            }
        }
    }

    // Ensure sorted and deduped
    candidates.sort_by(|x, y| lex_cmp(x, y));
    candidates.dedup();

    // Verify arity
    debug_assert!(candidates.iter().all(|c| c.len() == k));

    candidates
}

fn all_subsets_frequent(candidate: &Vec<ItemId>, prev_set: &FastHashSet<Vec<ItemId>>) -> bool {
    // Every (k-1)-subset of candidate must be in prev_set
    let k = candidate.len();
    for i in 0..k {
        let mut subset: SmallVec<[ItemId; 8]> = SmallVec::with_capacity(k - 1);
        for (idx, &it) in candidate.iter().enumerate() {
            if idx != i { subset.push(it); }
        }
        if !prev_set.contains(&subset.to_vec()) { return false; }
    }
    true
}

fn count_candidates(
    transactions: &[Vec<ItemId>],
    candidates: &[Vec<ItemId>],
    candidate_set: &FastHashSet<Vec<ItemId>>,
    chunk_size: usize,
) -> FastHashMap<Vec<ItemId>, usize> {
    if candidates.is_empty() { return FastHashMap::default(); }
    let k = candidates[0].len();

    let per_chunk: Vec<FastHashMap<Vec<ItemId>, usize>> = transactions
        .par_chunks(chunk_size)
        .map(|chunk| {
            let mut local: FastHashMap<Vec<ItemId>, usize> = FastHashMap::default();
            for t in chunk {
                if t.len() < k { continue; }
                // enumerate k-combinations of t and increment if in candidate_set
                enumerate_combinations(&t, k, |combo| {
                    let key: Vec<ItemId> = combo.to_vec();
                    if candidate_set.contains(&key) {
                        *local.entry(key).or_insert(0) += 1;
                    }
                });
            }
            local
        })
        .collect();

    per_chunk.into_iter().fold(FastHashMap::default(), |mut acc, m| {
        for (k, v) in m {
            *acc.entry(k).or_insert(0) += v;
        }
        acc
    })
}

fn enumerate_combinations<F>(items: &[ItemId], k: usize, mut f: F)
where
    F: FnMut(&[ItemId]),
{
    let n = items.len();
    if k == 0 || k > n { return; }
    let mut idx: Vec<usize> = (0..k).collect();
    loop {
        // Build a small contiguous slice by copying indices; avoid heap allocations by using SmallVec
        let mut temp: SmallVec<[ItemId; 8]> = SmallVec::with_capacity(k);
        for &i in &idx {
            temp.push(items[i]);
        }
        f(temp.as_slice());

        // generate next
        let mut i = k;
        while i > 0 {
            i -= 1;
            if idx[i] != i + n - k {
                idx[i] += 1;
                for j in i + 1..k {
                    idx[j] = idx[j - 1] + 1;
                }
                break;
            }
        }
        if i == 0 && idx[0] == n - k { break; }
        if i == 0 && idx[0] > n - k { break; }
        if idx[0] == n - k + 1 { break; }
        if idx[k - 1] >= n { break; }
    }
}
