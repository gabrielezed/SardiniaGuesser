use std::collections::BTreeSet;

use guesser_core::geography::{
    BoundingBox, GeographicDataset, GeographicGroup, GeographicGroupId, GeographicGroupKind,
};

const ATLAS: &str = include_str!("../../../data/runtime/sardinia-2026.json");

fn atlas() -> GeographicDataset {
    GeographicDataset::from_json(ATLAS).unwrap()
}

#[test]
fn official_vintage_counts_and_memberships() {
    let dataset = atlas();
    assert_eq!(dataset.provenance.reference_date, "2026-01-01");
    assert_eq!(dataset.provenance.projected_crs, "EPSG:32632");
    assert_eq!(dataset.municipalities().len(), 377);
    assert_eq!(dataset.groups().len(), 8);
    let expected = [
        ("113", 26),
        ("114", 53),
        ("115", 87),
        ("116", 23),
        ("117", 28),
        ("119", 24),
        ("312", 66),
        ("318", 70),
    ];
    for (code, count) in expected {
        let group = dataset
            .groups()
            .iter()
            .find(|group| group.istat_code.as_deref() == Some(code))
            .unwrap();
        assert_eq!(dataset.group_members(group.id).len(), count);
        let kind = if ["312", "318"].contains(&code) {
            GeographicGroupKind::MetropolitanCity
        } else {
            GeographicGroupKind::Province
        };
        assert_eq!(group.kind, kind);
    }
}

#[test]
fn municipalities_use_official_codes_and_preserve_islands_and_scale() {
    let dataset = atlas();
    for (name, code, group, parts) in [
        ("Cagliari", "118006", "318", 1),
        ("Sassari", "112050", "312", 2),
        ("Alghero", "112001", "312", 5),
        ("Nuoro", "114027", "114", 1),
        ("Oristano", "115045", "115", 1),
        ("La Maddalena", "113012", "113", 69),
        ("Carloforte", "119004", "119", 6),
        ("Baradili", "115010", "115", 1),
        ("Cuglieri", "115020", "115", 6),
    ] {
        let item = dataset
            .municipalities()
            .iter()
            .find(|item| item.name == name)
            .unwrap();
        assert_eq!(item.istat_code, code, "{name}");
        assert_eq!(
            dataset
                .group(item.administrative_group)
                .unwrap()
                .istat_code
                .as_deref(),
            Some(group)
        );
        let geometry = dataset.geometry(item.id).unwrap();
        assert_eq!(geometry.svg_path.matches('M').count(), parts);
    }
    let municipality_bounds = |name| {
        dataset
            .municipalities()
            .iter()
            .find(|item| item.name == name)
            .unwrap()
            .geometry
            .render_bounds
    };
    assert!(
        municipality_bounds("Baradili").width() < municipality_bounds("Sassari").width() / 10.0
    );
    assert!(municipality_bounds("La Maddalena").max_y < municipality_bounds("Cagliari").min_y);
    assert!(municipality_bounds("Carloforte").max_x < municipality_bounds("Cagliari").min_x);
}

#[test]
fn every_svg_path_matches_its_metadata() {
    let dataset = atlas();
    let mut total_rings = 0;
    for item in dataset.municipalities() {
        let mut points = Vec::new();
        for ring in item.geometry.svg_path.split_terminator('z') {
            let (start, offsets) = ring.strip_prefix('M').unwrap().split_once('l').unwrap();
            let numbers = |part: &str| {
                part.split_ascii_whitespace()
                    .map(|number| (number.parse::<f64>().unwrap() * 1_000_000.0).round() as i64)
                    .collect::<Vec<_>>()
            };
            let start = numbers(start);
            assert_eq!(start.len(), 2);
            let (mut x, mut y) = (start[0], start[1]);
            points.push((x, y));
            let offsets = numbers(offsets);
            assert!(offsets.len() >= 4 && offsets.len().is_multiple_of(2));
            for delta in offsets.as_chunks::<2>().0 {
                x += delta[0];
                y += delta[1];
                points.push((x, y));
            }
            total_rings += 1;
        }
        let bounds = BoundingBox {
            min_x: points.iter().map(|point| point.0).min().unwrap() as f64 / 1_000_000.0,
            max_x: points.iter().map(|point| point.0).max().unwrap() as f64 / 1_000_000.0,
            min_y: points.iter().map(|point| point.1).min().unwrap() as f64 / 1_000_000.0,
            max_y: points.iter().map(|point| point.1).max().unwrap() as f64 / 1_000_000.0,
        };
        assert_eq!(bounds, item.geometry.render_bounds, "{}", item.name);
    }
    assert_eq!(total_rings, 584);
}

#[test]
fn union_deduplicates_overlapping_historical_and_administrative_memberships() {
    let mut dataset = atlas();
    let historical = [GeographicGroupId(101), GeographicGroupId(102)];
    for id in historical {
        dataset.groups.push(GeographicGroup {
            id,
            kind: GeographicGroupKind::HistoricalArea,
            name: format!("Test area {}", id.0),
            istat_code: None,
            source: "Synthetic test".into(),
        });
    }
    let first = &mut dataset.municipalities[0];
    first.historical_groups.extend(historical);
    let first_id = first.id;
    let admin = first.administrative_group;
    dataset.validate().unwrap();
    let members = dataset.union_members(&[admin, historical[0], historical[1], admin]);
    assert_eq!(members.len(), dataset.group_members(admin).len());
    assert_eq!(
        members
            .iter()
            .map(|item| item.id)
            .collect::<BTreeSet<_>>()
            .len(),
        members.len()
    );
    assert_eq!(dataset.group_members(historical[0])[0].id, first_id);
    assert!(dataset.union_members(&[]).is_empty());
}

#[test]
fn dataset_rejects_malformed_and_inconsistent_inputs() {
    assert!(GeographicDataset::from_json("{ bad json").is_err());
    let mut dataset = atlas();
    dataset.schema_version += 1;
    assert!(GeographicDataset::from_json(&serde_json::to_string(&dataset).unwrap()).is_err());
    let mut dataset = atlas();
    dataset.municipalities[0].administrative_group = GeographicGroupId(1000);
    assert!(dataset.validate().is_err());
    let mut dataset = atlas();
    dataset.municipalities[0]
        .historical_groups
        .push(dataset.groups[0].id);
    assert!(dataset.validate().is_err());
    let mut dataset = atlas();
    dataset.municipalities[0].id = dataset.municipalities[1].id;
    assert!(dataset.validate().is_err());
    let mut dataset = atlas();
    dataset.municipalities[0].istat_code = dataset.municipalities[1].istat_code.clone();
    assert!(dataset.validate().is_err());
    let mut dataset = atlas();
    dataset.municipalities[0].geometry.render_bounds.max_x = f64::INFINITY;
    assert!(dataset.validate().is_err());
    let mut dataset = atlas();
    dataset.municipalities[0].geometry.svg_path.clear();
    assert!(dataset.validate().is_err());
}
