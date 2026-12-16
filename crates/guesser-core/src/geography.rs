use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::adjacency::Adjacency;

pub const SCHEMA_VERSION: u32 = 2;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct MunicipalityId(pub u32);

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct GeographicGroupId(pub u32);

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GeographicGroupKind {
    Province,
    MetropolitanCity,
    HistoricalArea,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct BoundingBox {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl BoundingBox {
    pub fn width(self) -> f64 {
        self.max_x - self.min_x
    }

    pub fn height(self) -> f64 {
        self.max_y - self.min_y
    }

    pub fn is_valid(self) -> bool {
        self.width().is_finite()
            && self.height().is_finite()
            && self.width() > 0.0
            && self.height() > 0.0
    }

    pub fn union(self, other: Self) -> Self {
        Self {
            min_x: self.min_x.min(other.min_x),
            min_y: self.min_y.min(other.min_y),
            max_x: self.max_x.max(other.max_x),
            max_y: self.max_y.max(other.max_y),
        }
    }

    pub fn contains(self, other: Self) -> bool {
        self.min_x <= other.min_x
            && self.min_y <= other.min_y
            && self.max_x >= other.max_x
            && self.max_y >= other.max_y
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MunicipalityGeometry {
    pub projected_bounds: BoundingBox,
    pub render_bounds: BoundingBox,
    pub svg_path: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Municipality {
    pub id: MunicipalityId,
    pub name: String,
    /// ISTAT municipality code at the dataset reference date.
    pub istat_code: String,
    pub administrative_group: GeographicGroupId,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub historical_groups: Vec<GeographicGroupId>,
    pub geometry: MunicipalityGeometry,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct GeographicGroup {
    pub id: GeographicGroupId,
    pub kind: GeographicGroupKind,
    pub name: String,
    pub istat_code: Option<String>,
    /// Source publication for this grouping.
    pub source: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct GeographicProvenance {
    pub publisher: String,
    pub reference_date: String,
    pub projected_crs: String,
    pub source_urls: Vec<String>,
    pub license_url: String,
    pub transformation: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct GeographicDataset {
    pub schema_version: u32,
    pub provenance: GeographicProvenance,
    pub projected_bounds: BoundingBox,
    pub render_bounds: BoundingBox,
    pub groups: Vec<GeographicGroup>,
    pub municipalities: Vec<Municipality>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adjacency: Option<Adjacency>,
}

#[derive(Debug)]
pub struct DatasetError(String);

impl fmt::Display for DatasetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for DatasetError {}

impl GeographicDataset {
    pub fn from_json(json: &str) -> Result<Self, DatasetError> {
        let dataset: Self =
            serde_json::from_str(json).map_err(|error| DatasetError(error.to_string()))?;
        dataset.validate()?;
        Ok(dataset)
    }

    pub fn municipalities(&self) -> &[Municipality] {
        &self.municipalities
    }

    pub fn municipality(&self, id: MunicipalityId) -> Option<&Municipality> {
        self.municipalities.iter().find(|item| item.id == id)
    }

    pub fn geometry(&self, id: MunicipalityId) -> Option<&MunicipalityGeometry> {
        self.municipality(id)
            .map(|municipality| &municipality.geometry)
    }

    pub fn groups(&self) -> &[GeographicGroup] {
        &self.groups
    }

    pub fn group(&self, id: GeographicGroupId) -> Option<&GeographicGroup> {
        self.groups.iter().find(|item| item.id == id)
    }

    pub fn group_members(&self, id: GeographicGroupId) -> Vec<&Municipality> {
        self.union_members(&[id])
    }

    /// Returns each matching municipality once, in dataset order.
    pub fn union_members(&self, groups: &[GeographicGroupId]) -> Vec<&Municipality> {
        let groups: BTreeSet<_> = groups.iter().copied().collect();
        self.municipalities
            .iter()
            .filter(|item| {
                groups.contains(&item.administrative_group)
                    || item.historical_groups.iter().any(|id| groups.contains(id))
            })
            .collect()
    }

    pub fn validate(&self) -> Result<(), DatasetError> {
        if !matches!(
            (self.schema_version, &self.adjacency),
            (1, None) | (SCHEMA_VERSION, Some(_))
        ) {
            return Err(DatasetError(format!(
                "Unsupported geography schema {}",
                self.schema_version
            )));
        }
        if !self.projected_bounds.is_valid()
            || !self.render_bounds.is_valid()
            || self.municipalities.is_empty()
        {
            return Err(DatasetError("Missing or invalid dataset extent".into()));
        }

        let mut group_ids = BTreeSet::new();
        let mut group_codes = BTreeSet::new();
        for group in &self.groups {
            let code_is_valid = match (&group.kind, &group.istat_code) {
                (GeographicGroupKind::HistoricalArea, None) => true,
                (GeographicGroupKind::HistoricalArea, Some(_)) | (_, None) => false,
                (_, Some(code)) => is_code(code, 3) && group_codes.insert(code),
            };
            if group.id.0 == 0
                || !group_ids.insert(group.id)
                || !is_name(&group.name)
                || group.source.trim().is_empty()
                || !code_is_valid
            {
                return Err(DatasetError(format!(
                    "Invalid or duplicate group {:?}",
                    group.id
                )));
            }
        }

        let mut ids = BTreeSet::new();
        let mut codes = BTreeSet::new();
        let mut names = BTreeSet::new();
        for municipality in &self.municipalities {
            let geometry = &municipality.geometry;
            if municipality.id.0 == 0
                || !ids.insert(municipality.id)
                || !is_code(&municipality.istat_code, 6)
                || !codes.insert(&municipality.istat_code)
                || !is_name(&municipality.name)
                || !names.insert(&municipality.name)
                || !geometry.projected_bounds.is_valid()
                || !geometry.render_bounds.is_valid()
                || !self.projected_bounds.contains(geometry.projected_bounds)
                || !self.render_bounds.contains(geometry.render_bounds)
                || geometry.svg_path.trim().is_empty()
            {
                return Err(DatasetError(format!(
                    "Invalid or duplicate municipality {:?}",
                    municipality.id
                )));
            }

            let admin = self.group(municipality.administrative_group);
            let mut historical = BTreeSet::new();
            if !admin.is_some_and(|group| group.kind != GeographicGroupKind::HistoricalArea)
                || !municipality.historical_groups.iter().all(|id| {
                    historical.insert(id)
                        && self
                            .group(*id)
                            .is_some_and(|group| group.kind == GeographicGroupKind::HistoricalArea)
                })
            {
                return Err(DatasetError(format!(
                    "Invalid memberships for municipality {:?}",
                    municipality.id
                )));
            }
        }
        if self
            .adjacency
            .as_ref()
            .is_some_and(|graph| !graph.is_valid(&ids))
        {
            return Err(DatasetError("Invalid municipality adjacency".into()));
        }
        Ok(())
    }
}

fn is_code(code: &str, length: usize) -> bool {
    code.len() == length && code.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_name(name: &str) -> bool {
    !name.is_empty() && name == name.trim() && !name.chars().any(char::is_control)
}
