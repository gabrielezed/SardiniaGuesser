mod geometry;
mod historical;

use std::collections::BTreeMap;
use std::error::Error;
use std::{env, fs};

use geometry::{Map, svg_offset};
use guesser_core::adjacency::Adjacency;
use guesser_core::geography::{
    BoundingBox, GeographicDataset, GeographicGroup, GeographicGroupId, GeographicGroupKind,
    GeographicProvenance, Municipality, MunicipalityId, SCHEMA_VERSION,
};
use serde::Deserialize;

const SOURCE_MANIFEST: &str = include_str!("../../../data/istat-2026-sources.json");
const IDS: &str = include_str!("../../../data/istat-2026-ids.json");
const CODES_PUBLICATION: &str =
    "https://www.istat.it/classificazione/codici-dei-comuni-delle-province-e-delle-regioni/";

#[derive(Deserialize)]
struct SourceManifest {
    publisher: String,
    reference_date: String,
    license_url: String,
    projected_crs: String,
    expected_municipalities: usize,
    expected_groups: usize,
    sources: Vec<Source>,
}

#[derive(Deserialize)]
struct Source {
    url: String,
}

#[derive(Deserialize)]
struct IdRegistry {
    municipalities: BTreeMap<String, MunicipalityId>,
    groups: BTreeMap<String, GeographicGroupId>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct CodeRow {
    code: String,
    name: String,
    group_code: String,
    group_name: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if let Some((command, rest)) = args.split_first()
        && command == "historical"
    {
        return historical::import(rest);
    }
    let [profile, detailed, candidate, codes, output] = args.as_slice() else {
        return Err("Usage: geo-import <general|detailed> <reference.json> <candidate.json> <codes.json> <output.json>".into());
    };
    let map = Map::from_json(&fs::read_to_string(candidate)?)?;
    let reference = Map::from_json(&fs::read_to_string(detailed)?)?;
    let neighbours = map.compare_topology(&reference)?;
    map.validate_polygons()?;
    let (polygons, holes, vertices) = map.stats();

    let manifest = serde_json::from_str(SOURCE_MANIFEST)?;
    let ids: IdRegistry = serde_json::from_str(IDS)?;
    let mut edges = Vec::new();
    for (a, b) in neighbours {
        let mut edge = [
            *ids.municipalities.get(a).ok_or("Missing neighbour ID")?,
            *ids.municipalities.get(b).ok_or("Missing neighbour ID")?,
        ];
        edge.sort_unstable();
        edges.push(edge);
    }
    edges.sort_unstable();
    let neighbours = edges.len();
    let codes = serde_json::from_str(&fs::read_to_string(codes)?)?;
    let profile = profile.to_str().ok_or("Invalid UTF-8 in profile")?;
    let dataset = assemble(
        map,
        codes,
        manifest,
        ids,
        profile,
        Adjacency::from_edges(edges),
    )?;
    let mut json = serde_json::to_string(&dataset)?;
    json.push('\n');
    fs::write(output, &json)?;
    println!(
        "{} municipalities; {} groups; {polygons} polygons; {holes} holes; {vertices} vertices; {neighbours} neighbour pairs; {} bytes",
        dataset.municipalities().len(),
        dataset.groups().len(),
        json.len()
    );
    Ok(())
}

fn assemble(
    map: Map,
    rows: Vec<CodeRow>,
    manifest: SourceManifest,
    ids: IdRegistry,
    profile: &str,
    adjacency: Adjacency,
) -> Result<GeographicDataset, Box<dyn Error>> {
    let transformation = match profile {
        "general" => {
            "ISTAT generalized boundaries; Mapshaper 0.8.23 filter; kilometre SVG units at millimetre precision"
        }
        "detailed" => {
            "ISTAT detailed boundaries; Mapshaper 0.8.23 filter and 5 m Douglas–Peucker; kilometre SVG units at millimetre precision"
        }
        _ => return Err(format!("Unknown profile {profile}").into()),
    };
    if map.features.len() != manifest.expected_municipalities
        || rows.len() != manifest.expected_municipalities
        || ids.municipalities.len() != manifest.expected_municipalities
        || ids.groups.len() != manifest.expected_groups
    {
        return Err(
            "Unexpected counts in boundaries, administrative register or ID registry".into(),
        );
    }
    let projected_bounds = map.bounds().ok_or("No geometry bounds")?;
    let render_bounds = BoundingBox {
        min_x: 0.0,
        min_y: 0.0,
        max_x: svg_offset(projected_bounds.width()),
        max_y: svg_offset(projected_bounds.height()),
    };
    let mut municipalities = Vec::new();
    let mut groups = BTreeMap::<_, GeographicGroup>::new();
    for row in rows {
        let (properties, _) = map
            .features
            .get(&row.code)
            .ok_or_else(|| format!("No boundary for {}", row.code))?;
        if properties.name != row.name || row.group_code.parse::<u32>()? != properties.group {
            return Err(format!(
                "Shapefile / code table conflict for {}: {}/{:?} vs {}/{}",
                row.code, properties.group, properties.name, row.group_code, row.name
            )
            .into());
        }
        let id = *ids
            .municipalities
            .get(&row.code)
            .ok_or("Missing municipality ID")?;
        let administrative_group = *ids.groups.get(&row.group_code).ok_or("Missing group ID")?;
        let group = groups
            .entry(administrative_group)
            .or_insert_with(|| GeographicGroup {
                id: administrative_group,
                kind: if row.group_name.starts_with("Città metropolitana") {
                    GeographicGroupKind::MetropolitanCity
                } else {
                    GeographicGroupKind::Province
                },
                name: row.group_name.clone(),
                istat_code: Some(row.group_code),
                source: CODES_PUBLICATION.into(),
            });
        if group.name != row.group_name {
            return Err(
                format!("Conflicting official group labels for {administrative_group:?}").into(),
            );
        }
        municipalities.push(Municipality {
            id,
            name: row.name,
            istat_code: row.code.clone(),
            administrative_group,
            historical_groups: Vec::new(),
            geometry: map
                .runtime_geometry(&row.code, projected_bounds)
                .ok_or("Missing bounds")?,
        });
    }
    if groups.len() != manifest.expected_groups {
        return Err("Unexpected number of joined groups".into());
    }
    municipalities.sort_by_key(|item| item.id);
    let dataset = GeographicDataset {
        schema_version: SCHEMA_VERSION,
        provenance: GeographicProvenance {
            publisher: manifest.publisher,
            reference_date: manifest.reference_date,
            projected_crs: manifest.projected_crs,
            source_urls: manifest
                .sources
                .into_iter()
                .map(|source| source.url)
                .collect(),
            license_url: manifest.license_url,
            transformation: transformation.into(),
        },
        projected_bounds,
        render_bounds,
        groups: groups.into_values().collect(),
        municipalities,
        adjacency: Some(adjacency),
    };
    dataset.validate()?;
    Ok(dataset)
}
