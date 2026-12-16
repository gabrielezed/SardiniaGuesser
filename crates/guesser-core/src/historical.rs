use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::geography::{BoundingBox, GeographicDataset, MunicipalityGeometry, MunicipalityId};

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct HistoricalRegionId(pub u32);

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Review {
    Proposed,
    Approved,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct HistoricalRegion {
    pub id: HistoricalRegionId,
    pub name: String,
    pub aliases: Vec<String>,
    pub parent: Option<HistoricalRegionId>,
    pub aggregate: bool,
    pub source: String,
    pub review: Review,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Membership {
    pub region: HistoricalRegionId,
    pub municipality: MunicipalityId,
    pub source: String,
    pub rationale: String,
    pub review: Review,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct HistoricalGeometry {
    pub region: HistoricalRegionId,
    pub geometry: MunicipalityGeometry,
    pub source: String,
    pub method: String,
    pub review: Review,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct HistoricalDataset {
    pub version: String,
    pub render_bounds: BoundingBox,
    pub regions: Vec<HistoricalRegion>,
    pub memberships: Vec<Membership>,
    pub geometries: Vec<HistoricalGeometry>,
}

impl HistoricalDataset {
    pub fn from_partition_json(
        json: &str,
        atlas: &GeographicDataset,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let dataset: Self = serde_json::from_str(json)?;
        dataset.validate_partition(atlas)?;
        Ok(dataset)
    }

    /// The production map partitions the contemporary atlas. Fixtures and
    /// historical research can still use the more general validation contract.
    pub fn validate_partition(&self, atlas: &GeographicDataset) -> Result<(), &'static str> {
        self.validate(atlas)?;
        let approved: BTreeSet<_> = self.approved_regions().map(|region| region.id).collect();
        let mut seen = BTreeSet::new();
        let mut populated = BTreeSet::new();
        if self.memberships.iter().any(|row| {
            populated.insert(row.region);
            row.review != Review::Approved || !seen.insert(row.municipality)
        }) || seen.len() != atlas.municipalities().len()
            || populated != approved
        {
            return Err("Historical primary memberships must cover the atlas exactly once");
        }
        if approved.len() != self.regions.len()
            || approved.len() != self.geometries.len()
            || approved.iter().any(|id| self.geometry(*id).is_none())
            || self.render_bounds != atlas.render_bounds
        {
            return Err(
                "Historical partition must have geometry for every region in the atlas extent",
            );
        }
        Ok(())
    }

    pub fn region(&self, id: HistoricalRegionId) -> Option<&HistoricalRegion> {
        self.regions.iter().find(|region| region.id == id)
    }

    pub fn approved_regions(&self) -> impl Iterator<Item = &HistoricalRegion> {
        self.regions
            .iter()
            .filter(|region| region.review == Review::Approved && !region.aggregate)
    }

    pub fn geometry(&self, id: HistoricalRegionId) -> Option<&MunicipalityGeometry> {
        self.geometries
            .iter()
            .find(|entry| entry.region == id && entry.review == Review::Approved)
            .map(|entry| &entry.geometry)
    }

    pub fn membership_groups(&self) -> impl Iterator<Item = &HistoricalRegion> {
        self.approved_regions().filter(|region| {
            self.memberships
                .iter()
                .any(|row| row.region == region.id && row.review == Review::Approved)
        })
    }

    pub fn union_members(&self, regions: &[HistoricalRegionId]) -> BTreeSet<MunicipalityId> {
        let selected: BTreeSet<_> = self
            .approved_regions()
            .map(|region| region.id)
            .filter(|id| regions.contains(id))
            .collect();
        self.memberships
            .iter()
            .filter(|row| row.review == Review::Approved && selected.contains(&row.region))
            .map(|row| row.municipality)
            .collect()
    }

    pub fn validate(&self, atlas: &GeographicDataset) -> Result<(), &'static str> {
        if self.version.trim().is_empty() || !self.render_bounds.is_valid() {
            return Err("Missing historical version or render extent");
        }
        let mut ids = BTreeSet::new();
        let mut names = BTreeMap::new();
        for region in &self.regions {
            if region.id.0 == 0 || !ids.insert(region.id) || region.source.trim().is_empty() {
                return Err("Invalid historical region identity");
            }
            for name in std::iter::once(&region.name).chain(&region.aliases) {
                if name.trim().is_empty()
                    || names
                        .insert(name.as_str(), region.id)
                        .is_some_and(|id| id != region.id)
                {
                    return Err("Ambiguous historical name or alias");
                }
            }
        }
        for region in &self.regions {
            let mut cursor = region.parent;
            let mut chain = BTreeSet::from([region.id]);
            while let Some(id) = cursor {
                if !chain.insert(id) {
                    return Err("Historical hierarchy contains a cycle");
                }
                cursor = self.region(id).ok_or("Unknown historical parent")?.parent;
            }
        }
        let mut geometries = BTreeSet::new();
        if self.geometries.iter().any(|entry| {
            !ids.contains(&entry.region)
                || !geometries.insert(entry.region)
                || entry.source.trim().is_empty()
                || entry.method.trim().is_empty()
                || !entry.geometry.render_bounds.is_valid()
                || !entry.geometry.projected_bounds.is_valid()
                || !self.render_bounds.contains(entry.geometry.render_bounds)
                || entry.geometry.svg_path.trim().is_empty()
        }) {
            return Err("Invalid historical geometry");
        }
        if self.memberships.iter().any(|row| {
            !ids.contains(&row.region)
                || atlas.municipality(row.municipality).is_none()
                || row.source.trim().is_empty()
                || row.rationale.trim().is_empty()
        }) {
            return Err("Invalid historical membership");
        }
        Ok(())
    }
}
