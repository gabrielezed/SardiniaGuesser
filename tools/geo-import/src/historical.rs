use std::collections::BTreeMap;
use std::error::Error;
use std::ffi::OsString;
use std::fs;

use guesser_core::{
    geography::{GeographicDataset, MunicipalityId},
    historical::{
        HistoricalDataset, HistoricalGeometry, HistoricalRegion, HistoricalRegionId, Membership,
        Review,
    },
};
use serde::Deserialize;

use crate::geometry::Map;

#[derive(Deserialize)]
struct Assignments {
    version: String,
    atlas_reference_date: String,
    regions: Vec<Region>,
    memberships: Vec<Assignment>,
}

#[derive(Deserialize)]
struct Region {
    id: HistoricalRegionId,
    name: String,
    source: String,
}

#[derive(Deserialize)]
struct Assignment {
    municipality: MunicipalityId,
    region: HistoricalRegionId,
}

pub fn import(args: &[OsString]) -> Result<(), Box<dyn Error>> {
    let [assignments, atlas, municipal, dissolved, output] = args else {
        return Err("Usage: geo-import historical <assignments.json> <atlas.json> <municipal.json> <dissolved.json> <output.json>".into());
    };
    let source: Assignments = serde_json::from_str(&fs::read_to_string(assignments)?)?;
    let atlas = GeographicDataset::from_json(&fs::read_to_string(atlas)?)?;
    let municipal = Map::from_json(&fs::read_to_string(municipal)?)?;
    let dissolved = Map::from_json(&fs::read_to_string(dissolved)?)?;
    if source.atlas_reference_date != atlas.provenance.reference_date
        || municipal.features.len() != atlas.municipalities().len()
        || dissolved.features.len() != source.regions.len()
    {
        return Err("Unexpected vintage or feature count".into());
    }
    for item in atlas.municipalities() {
        let geometry = municipal
            .runtime_geometry(&item.istat_code, atlas.projected_bounds)
            .ok_or("Missing municipal geometry")?;
        if geometry.svg_path != item.geometry.svg_path {
            return Err(format!(
                "Municipal geometry differs from the runtime atlas: {}",
                item.name
            )
            .into());
        }
    }

    let mut members = BTreeMap::<_, Vec<_>>::new();
    let mut memberships = Vec::new();
    for row in source.memberships {
        let municipality = atlas
            .municipality(row.municipality)
            .ok_or("Unknown municipality ID")?;
        members
            .entry(row.region)
            .or_default()
            .push(municipality.istat_code.as_str());
        memberships.push(Membership {
            region: row.region,
            municipality: row.municipality,
            source: source.version.clone(),
            rationale: "Conventional primary membership; see historical-geography.md".into(),
            review: Review::Approved,
        });
    }

    dissolved.validate_polygons()?;
    let mut regions = Vec::new();
    let mut geometries = Vec::new();
    for row in source.regions {
        let key = row.id.0.to_string();
        let codes = members
            .get(&row.id)
            .ok_or("Historical region without members")?;
        if !dissolved.matches_dissolve(&key, &municipal, codes) {
            return Err(format!(
                "Dissolved boundary does not match municipal edges for {}",
                row.name
            )
            .into());
        }
        let geometry = dissolved
            .runtime_geometry(&key, atlas.projected_bounds)
            .ok_or("Missing dissolved geometry")?;
        geometries.push(HistoricalGeometry {
            region: row.id,
            geometry,
            source: format!("ISTAT Sardinia {}", source.atlas_reference_date),
            method: "Mapshaper 0.8.23 dissolve of the assigned municipal polygons".into(),
            review: Review::Approved,
        });
        regions.push(HistoricalRegion {
            id: row.id,
            name: row.name,
            aliases: Vec::new(),
            parent: None,
            aggregate: false,
            source: row.source,
            review: Review::Approved,
        });
    }
    let dataset = HistoricalDataset {
        version: source.version,
        render_bounds: atlas.render_bounds,
        regions,
        memberships,
        geometries,
    };
    dataset.validate_partition(&atlas)?;
    let (polygons, holes, vertices) = dissolved.stats();
    fs::write(output, serde_json::to_string(&dataset)? + "\n")?;
    println!(
        "{} regions; {} municipalities; {polygons} polygons; {holes} holes; {vertices} vertices",
        dataset.regions.len(),
        dataset.memberships.len(),
    );
    Ok(())
}
