use crate::apriori::FastHashMap;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// Compact integer identifier for a unique item label.
///
/// We use `u32` to keep memory usage low while still supporting
/// very large vocabularies (up to ~4 billion distinct items).
///
/// IDs are assigned densely starting from 0 so that the reverse
/// mapping can be stored in a `Vec`, enabling O(1) decode and
/// efficient sorting/deduplication of transactions.
pub type ItemId = u32;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ItemEncoder {
    /// Forward map: string label -> `ItemId`.
    ///
    /// This is effectively a cache derived from `id_to_str` that provides
    /// O(1) amortized lookup when encoding. It is marked `#[serde(skip)]`
    /// because it is redundant: only `id_to_str` is needed to fully
    /// describe the mapping. If an `ItemEncoder` is deserialized, this map
    /// will be empty; populate it again by calling `encode_str` for any
    /// existing labels you plan to re-encode, or rebuild it from
    /// `id_to_str` externally if needed.
    #[serde(skip)]
    str_to_id: FastHashMap<String, ItemId>,
    /// Reverse map: index is the `ItemId`, value is the original string label.
    ///
    /// The invariant maintained by the encoder is that a label's `ItemId`
    /// is exactly its index in this vector. New labels are appended and get
    /// monotonically increasing IDs.
    id_to_str: Vec<String>,
}

impl ItemEncoder {
    /// Create a new, empty encoder.
    pub fn new() -> Self {
        Self {
            str_to_id: FastHashMap::default(),
            id_to_str: Vec::new(),
        }
    }

    /// Encode a single string label to its stable `ItemId`.
    ///
    /// - If the label has been seen before, returns the existing ID.
    /// - Otherwise assigns the next available ID and stores an owned copy
    ///   of the string in `id_to_str`.
    ///
    /// Accepts `Into<Cow<'a, str>>` so callers can pass either `&str` or
    /// `String` without forcing an allocation when not needed. We only
    /// allocate when we actually insert a new label.
    pub fn encode_str<'a>(&mut self, s: impl Into<Cow<'a, str>>) -> ItemId {
        let s_cow = s.into();
        if let Some(&id) = self.str_to_id.get(s_cow.as_ref()) {
            return id;
        }
        let id = self.id_to_str.len() as ItemId;
        self.id_to_str.push(s_cow.into_owned());
        self.str_to_id
            .insert(self.id_to_str[id as usize].clone(), id);
        id
    }

    /// Encode an iterable of item labels representing a single transaction.
    ///
    /// The returned vector of `ItemId`s is:
    /// - Sorted (ascending) for deterministic ordering and efficient
    ///   downstream set operations.
    /// - Deduplicated, because duplicate items within a transaction are
    ///   semantically irrelevant to Apriori and would distort support counts.
    pub fn encode_transaction<'a>(
        &mut self,
        items: impl IntoIterator<Item = impl Into<Cow<'a, str>>>,
    ) -> Vec<ItemId> {
        let mut encoded: Vec<ItemId> = items.into_iter().map(|s| self.encode_str(s)).collect();
        encoded.sort_unstable();
        encoded.dedup();
        encoded
    }

    /// Decode an `ItemId` back to its original string label.
    /// Returns `None` if the ID is out of range.
    pub fn decode(&self, id: ItemId) -> Option<&str> {
        self.id_to_str.get(id as usize).map(|s| s.as_str())
    }

    /// Convenience helper to decode many IDs at once.
    /// Unknown IDs are skipped.
    pub fn decode_many(&self, ids: &[ItemId]) -> Vec<&str> {
        ids.iter().filter_map(|&id| self.decode(id)).collect()
    }

    /// Number of distinct labels that have been assigned an ID.
    pub fn len(&self) -> usize {
        self.id_to_str.len()
    }

    /// Returns true if no labels have been assigned an ID.
    pub fn is_empty(&self) -> bool {
        self.id_to_str.is_empty()
    }
}
