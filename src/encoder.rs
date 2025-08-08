use crate::apriori::FastHashMap;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

pub type ItemId = u32;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ItemEncoder {
    #[serde(skip)]
    str_to_id: FastHashMap<String, ItemId>,
    id_to_str: Vec<String>,
}

impl ItemEncoder {
    pub fn new() -> Self {
        Self { str_to_id: FastHashMap::default(), id_to_str: Vec::new() }
    }

    pub fn encode_str<'a>(&mut self, s: impl Into<Cow<'a, str>>) -> ItemId {
        let s_cow = s.into();
        if let Some(&id) = self.str_to_id.get(s_cow.as_ref()) {
            return id;
        }
        let id = self.id_to_str.len() as ItemId;
        self.id_to_str.push(s_cow.into_owned());
        self.str_to_id.insert(self.id_to_str[id as usize].clone(), id);
        id
    }

    pub fn encode_transaction<'a>(&mut self, items: impl IntoIterator<Item = impl Into<Cow<'a, str>>>) -> Vec<ItemId> {
        let mut encoded: Vec<ItemId> = items.into_iter().map(|s| self.encode_str(s)).collect();
        encoded.sort_unstable();
        encoded.dedup();
        encoded
    }

    pub fn decode(&self, id: ItemId) -> Option<&str> {
        self.id_to_str.get(id as usize).map(|s| s.as_str())
    }

    pub fn decode_many(&self, ids: &[ItemId]) -> Vec<&str> {
        ids.iter().filter_map(|&id| self.decode(id)).collect()
    }

    pub fn len(&self) -> usize { self.id_to_str.len() }
}
