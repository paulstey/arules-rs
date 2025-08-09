//! Horizontal Apriori implementation for mining frequent itemsets.
//!
//! Rationale and design notes:
//! - We use a horizontal (transaction-oriented) layout because it parallelizes naturally and
//!   works well for dense datasets. Candidate counting enumerates within transactions rather than
//!   scanning an inverted index.
//! - Determinism: transactions and itemsets are kept sorted and deduplicated; outputs are emitted
//!   in lexicographic order for stable results across runs.
//! - Parallelism: heavy steps (preprocessing, L1 counting, candidate counting) are chunked and
//!   executed with Rayon. We aggregate into local maps per chunk to minimize contention and then
//!   merge once.
//! - Performance: `ahash` is used for fast hash maps/sets; `SmallVec` avoids heap allocations for
//!   small temporary buffers during subset/combination generation.
//! - Pruning: candidate generation applies the Apriori property – every (k-1)-subset of a valid
//!   k-candidate must be frequent – to shrink the search space before counting.
//! - Assumptions: Inputs are `ItemId`-encoded and each transaction is treated as a set
//!   (duplicates removed). `ItemId` must have a total order for lexicographic joins.
use rayon::prelude::*;
use smallvec::SmallVec;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use crate::encoder::ItemId;

/// Fast hash map using `ahash` for tight counting loops.
pub type FastHashMap<K, V> = HashMap<K, V, ahash::RandomState>;
/// Fast hash set using `ahash` for fast membership checks.
pub type FastHashSet<K> = HashSet<K, ahash::RandomState>;

#[derive(Clone, Debug)]
/// Configuration for Apriori.
///
/// - `min_support_count`: minimum absolute support threshold.
/// - `max_k`: optional cap on itemset size; stops early if exceeded.
/// - `chunk_size`: transactions per parallel chunk during counting.
pub struct AprioriConfig {
    pub min_support_count: usize,
    pub max_k: Option<usize>,
    pub chunk_size: usize,
}

impl AprioriConfig {
    /// Construct with a `min_support_count` and default parameters.
    ///
    /// The default `chunk_size` (2048) balances overhead and load; tune for your data.
    pub fn new(min_support_count: usize) -> Self {
        Self {
            min_support_count,
            max_k: None,
            chunk_size: 2048,
        }
    }
}

#[derive(Clone, Debug)]
/// A frequent itemset with its absolute support count.
/// Items are sorted for deterministic ordering and joins.
pub struct FrequentItemset {
    pub items: Vec<ItemId>,
    pub support_count: usize,
}

/// Mine frequent itemsets with the horizontal Apriori algorithm.
///
/// Strategy:
/// - Preprocess transactions: sort, dedup (treat as sets) for determinism.
/// - Iterate over levels k = 1..: join frequent (k-1)-itemsets to form k-candidates,
///   prune using the Apriori property, then count using combination enumeration.
/// - Stop when no candidates remain or `max_k` is reached.
pub fn apriori_horizontal(
    transactions: &[Vec<ItemId>],
    config: &AprioriConfig,
) -> Vec<FrequentItemset> {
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
                Some(FrequentItemset {
                    items: vec![item],
                    support_count: count,
                })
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
        if let Some(max_k) = config.max_k
            && k > max_k {
                break;
            }

        let prev_level = frequent_levels.last().unwrap();
        let prev_itemsets: Vec<Vec<ItemId>> =
            prev_level.iter().map(|fi| fi.items.clone()).collect();
        let candidate_itemsets = generate_candidates(&prev_itemsets);
        if candidate_itemsets.is_empty() {
            break;
        }

        let candidate_set: FastHashSet<Vec<ItemId>> = candidate_itemsets.iter().cloned().collect();

        let counts = count_candidates(
            &preprocessed,
            &candidate_itemsets,
            &candidate_set,
            config.chunk_size,
        );
        let mut level_k: Vec<FrequentItemset> = counts
            .into_iter()
            .filter_map(|(items, count)| {
                if count >= config.min_support_count {
                    Some(FrequentItemset {
                        items,
                        support_count: count,
                    })
                } else {
                    None
                }
            })
            .collect();

        if level_k.is_empty() {
            break;
        }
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

/// Lexicographic compare for sorted `ItemId` vectors to ensure stable ordering.
fn lex_cmp(a: &[ItemId], b: &[ItemId]) -> Ordering {
    let n = a.len().min(b.len());
    for i in 0..n {
        match a[i].cmp(&b[i]) {
            Ordering::Equal => continue,
            non_eq => return non_eq,
        }
    }
    a.len().cmp(&b.len())
}

/// Parallel L1 (single-item) support counting using chunk-local maps then merging.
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

    per_chunk
        .into_iter()
        .fold(FastHashMap::default(), |mut acc, m| {
            for (k, v) in m {
                *acc.entry(k).or_insert(0) += v;
            }
            acc
        })
}

/// Join-and-prune to generate k-candidates from frequent (k-1)-itemsets.
/// Only pairs sharing a (k-2)-prefix are joined; prune if any (k-1)-subset is infrequent.
fn generate_candidates(prev_itemsets: &[Vec<ItemId>]) -> Vec<Vec<ItemId>> {
    if prev_itemsets.is_empty() {
        return Vec::new();
    }
    let k = prev_itemsets[0].len() + 1;

    let prev_set: FastHashSet<Vec<ItemId>> = prev_itemsets.iter().cloned().collect();

    let mut candidates: Vec<Vec<ItemId>> = Vec::new();
    for i in 0..prev_itemsets.len() {
        for j in (i + 1)..prev_itemsets.len() {
            let a = &prev_itemsets[i];
            let b = &prev_itemsets[j];
            if a.len() != b.len() {
                continue;
            }
            if a[..a.len() - 1] == b[..b.len() - 1] && a[a.len() - 1] < b[b.len() - 1] {
                let mut candidate = a.clone();
                candidate.push(b[b.len() - 1]);
                if all_subsets_frequent(&candidate, &prev_set) {
                    candidates.push(candidate);
                }
            } else {
                // As `prev_itemsets` are lexicographically sorted, a differing prefix means
                // no further `j` will share the same prefix with `i`; break early.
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

/// Check Apriori condition: every (k-1)-subset of `candidate` must be frequent.
/// Uses `SmallVec` to avoid heap allocations for small k.
fn all_subsets_frequent(candidate: &[ItemId], prev_set: &FastHashSet<Vec<ItemId>>) -> bool {
    // Every (k-1)-subset of candidate must be in prev_set
    let k = candidate.len();
    for i in 0..k {
        let mut subset: SmallVec<[ItemId; 8]> = SmallVec::with_capacity(k - 1);
        for (idx, &it) in candidate.iter().enumerate() {
            if idx != i {
                subset.push(it);
            }
        }
        // Use borrowed-slice lookup to avoid allocating when checking membership
        if !prev_set.contains(subset.as_slice()) {
            return false;
        }
    }
    true
}

/// Count supports for k-candidates by enumerating k-combinations per transaction.
/// Uses chunk-local maps and a fast `candidate_set` for membership testing.
fn count_candidates(
    transactions: &[Vec<ItemId>],
    candidates: &[Vec<ItemId>],
    candidate_set: &FastHashSet<Vec<ItemId>>,
    chunk_size: usize,
) -> FastHashMap<Vec<ItemId>, usize> {
    if candidates.is_empty() {
        return FastHashMap::default();
    }
    let k = candidates[0].len();

    let per_chunk: Vec<FastHashMap<Vec<ItemId>, usize>> = transactions
        .par_chunks(chunk_size)
        .map(|chunk| {
            let mut local: FastHashMap<Vec<ItemId>, usize> = FastHashMap::default();
            for t in chunk {
                if t.len() < k {
                    continue;
                }
                // Enumerate k-combinations of t; check membership using borrowed slice
                // to avoid allocating for negative cases. Allocate only on hits.
                enumerate_combinations(t, k, |combo| {
                    if candidate_set.contains(combo) {
                        let key: Vec<ItemId> = combo.to_vec();
                        *local.entry(key).or_insert(0) += 1;
                    }
                });
            }
            local
        })
        .collect();

    per_chunk
        .into_iter()
        .fold(FastHashMap::default(), |mut acc, m| {
            for (k, v) in m {
                *acc.entry(k).or_insert(0) += v;
            }
            acc
        })
}

/// Iterative, allocation-light k-combination enumeration from a sorted slice.
fn enumerate_combinations<F>(items: &[ItemId], k: usize, mut f: F)
where
    F: FnMut(&[ItemId]),
{
    let n = items.len();
    if k == 0 || k > n {
        return;
    }
    let mut idx: Vec<usize> = (0..k).collect();
    loop {
        // Emit current combination
        let mut temp: SmallVec<[ItemId; 8]> = SmallVec::with_capacity(k);
        for &i in &idx {
            temp.push(items[i]);
        }
        f(temp.as_slice());

        // Find rightmost index that can be incremented
        let mut i = k;
        while i > 0 && idx[i - 1] == (i - 1) + n - k {
            i -= 1;
        }
        if i == 0 {
            break;
        }

        // Increment this index and reset the tail
        idx[i - 1] += 1;
        for j in i..k {
            idx[j] = idx[j - 1] + 1;
        }
    }
}
