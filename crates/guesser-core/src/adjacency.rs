use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::geography::MunicipalityId;

/// Each undirected edge is stored once with the lower stable ID first.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(transparent)]
pub struct Adjacency(Vec<[MunicipalityId; 2]>);

impl Adjacency {
    pub fn from_edges(edges: Vec<[MunicipalityId; 2]>) -> Self {
        Self(edges)
    }

    pub fn edges(&self) -> &[[MunicipalityId; 2]] {
        &self.0
    }

    pub fn index(&self) -> BTreeMap<MunicipalityId, BTreeSet<MunicipalityId>> {
        let mut index = BTreeMap::<_, BTreeSet<_>>::new();
        for &[a, b] in &self.0 {
            index.entry(a).or_default().insert(b);
            index.entry(b).or_default().insert(a);
        }
        index
    }

    pub(crate) fn is_valid(&self, ids: &BTreeSet<MunicipalityId>) -> bool {
        self.0
            .iter()
            .all(|[a, b]| a < b && ids.contains(a) && ids.contains(b))
            && self.0.windows(2).all(|pair| pair[0] < pair[1])
    }
}
