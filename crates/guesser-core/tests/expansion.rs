use std::collections::BTreeSet;

use guesser_core::{
    adjacency::Adjacency,
    borders::BordersSession,
    classic::{ClassicSession, GameConfig, GameError, GamePhase},
    geography::{GeographicDataset, GeographicGroupId, MunicipalityId},
    historical::{
        HistoricalDataset, HistoricalGeometry, HistoricalRegion, HistoricalRegionId, Membership,
        Review,
    },
    subregions::{RegionPhase, SubregionsSession},
};

fn atlas() -> GeographicDataset {
    GeographicDataset::from_json(include_str!("../../../data/runtime/sardinia-2026.json")).unwrap()
}

#[test]
fn embedded_historical_partition_matches_its_source() {
    #[derive(serde::Deserialize)]
    struct Source {
        version: String,
        atlas_reference_date: String,
        regions: Vec<SourceRegion>,
        memberships: Vec<SourceMembership>,
    }
    #[derive(serde::Deserialize)]
    struct SourceRegion {
        id: HistoricalRegionId,
        name: String,
    }
    #[derive(serde::Deserialize)]
    struct SourceMembership {
        municipality: MunicipalityId,
        region: HistoricalRegionId,
    }

    let atlas = atlas();
    let source: Source =
        serde_json::from_str(include_str!("../../../data/historical-sardinia-1.json")).unwrap();
    let mut historical = HistoricalDataset::from_partition_json(
        include_str!("../../../data/runtime/historical-sardinia-2026.json"),
        &atlas,
    )
    .unwrap();
    assert_eq!(source.version, historical.version);
    assert_eq!(source.atlas_reference_date, atlas.provenance.reference_date);
    assert_eq!(source.regions.len(), historical.regions.len());
    assert_eq!(source.memberships.len(), historical.memberships.len());
    for (expected, actual) in source.regions.iter().zip(&historical.regions) {
        assert_eq!((expected.id, &expected.name), (actual.id, &actual.name));
        let geometry = historical.geometry(actual.id).unwrap();
        let bounds = historical
            .union_members(&[actual.id])
            .into_iter()
            .map(|id| atlas.geometry(id).unwrap().render_bounds)
            .reduce(guesser_core::geography::BoundingBox::union)
            .unwrap();
        assert_eq!(geometry.render_bounds, bounds);
    }
    for (expected, actual) in source.memberships.iter().zip(&historical.memberships) {
        assert_eq!(
            (expected.municipality, expected.region),
            (actual.municipality, actual.region)
        );
    }
    historical.memberships[0].municipality = historical.memberships[1].municipality;
    assert!(historical.validate_partition(&atlas).is_err());
}

#[test]
fn atlas_names_are_unambiguous_and_legacy_schema_still_loads() {
    let mut atlas = atlas();
    let names: BTreeSet<_> = atlas
        .municipalities()
        .iter()
        .map(|item| &item.name)
        .collect();
    assert_eq!(names.len(), 377);
    atlas.schema_version = 1;
    atlas.adjacency = None;
    GeographicDataset::from_json(&serde_json::to_string(&atlas).unwrap()).unwrap();
    atlas.municipalities[0].name = atlas.municipalities[1].name.clone();
    assert!(atlas.validate().is_err());
}

#[test]
fn official_adjacency_is_symmetric_and_contains_only_valid_unique_pairs() {
    let mut atlas = atlas();
    let graph = atlas.adjacency.as_ref().unwrap();
    assert_eq!(graph.edges().len(), 1062);
    let index = graph.index();
    for (&id, neighbours) in &index {
        assert!(atlas.municipality(id).is_some());
        assert!(!neighbours.contains(&id));
        for neighbour in neighbours {
            assert!(index[neighbour].contains(&id));
        }
    }
    let isolated: Vec<_> = atlas
        .municipalities()
        .iter()
        .filter(|item| !index.contains_key(&item.id))
        .map(|item| item.name.as_str())
        .collect();
    assert!(isolated.contains(&"Carloforte"));
    assert!(isolated.contains(&"La Maddalena"));

    let [a, b] = graph.edges()[0];
    for invalid in [
        vec![[a, a]],
        vec![[b, a]],
        vec![[a, b], [a, b]],
        vec![[a, MunicipalityId(u32::MAX)]],
    ] {
        atlas.adjacency = Some(Adjacency::from_edges(invalid));
        assert!(atlas.validate().is_err());
    }
}

#[test]
fn borders_excludes_isolated_starts_and_accepts_cross_scope_neighbours() {
    let mut atlas = atlas();
    let [a, b, c, isolated] = [1, 2, 3, 4].map(MunicipalityId);
    atlas.adjacency = Some(Adjacency::from_edges(vec![[a, b], [a, c]]));
    for item in &mut atlas.municipalities {
        item.administrative_group = match item.id {
            id if id == a || id == isolated => GeographicGroupId(1),
            _ => GeographicGroupId(2),
        };
    }
    atlas.validate().unwrap();
    let mut game = BordersSession::new(&atlas);
    game.start(
        &GameConfig {
            groups: vec![GeographicGroupId(1)],
        },
        2026,
    )
    .unwrap();
    let question = game.question().unwrap();
    assert_eq!(question.origin, a);
    assert_eq!(question.total, 1);
    assert_eq!(game.neighbours(), Some(&BTreeSet::from([b, c])));
    assert_eq!(game.advance(question), Err(GameError::InvalidTransition));
    let first = game.prompt().unwrap();
    assert_eq!(
        game.continue_prompt(first),
        Err(GameError::InvalidTransition)
    );
    assert_eq!(game.submit(first, a), Err(GameError::InvalidSelection));
    assert_eq!(
        game.submit(first, isolated),
        Err(GameError::InvalidSelection)
    );
    let wrong = if first.municipality == b { c } else { b };
    game.submit(first, wrong).unwrap();
    assert!(matches!(game.result(), Some(result) if !result.correct && result.selected == wrong));
    assert_eq!(
        game.submit(first, first.municipality),
        Err(GameError::InvalidTransition)
    );
    assert!(game.found().is_empty());
    game.continue_prompt(first).unwrap();
    let retry = game.prompt().unwrap();
    assert_eq!(retry.municipality, first.municipality);
    assert_eq!(
        game.submit(first, first.municipality),
        Err(GameError::InvalidTransition)
    );
    game.submit(retry, retry.municipality).unwrap();
    assert_eq!(game.found(), &BTreeSet::from([retry.municipality]));
    game.continue_prompt(retry).unwrap();
    let second = game.prompt().unwrap();
    assert_eq!(second.municipality, wrong);
    assert_eq!(
        game.submit(second, retry.municipality),
        Err(GameError::InvalidSelection)
    );
    game.submit(second, wrong).unwrap();
    assert_eq!(game.advance(question), Err(GameError::InvalidTransition));
    assert_eq!(game.found(), &BTreeSet::from([b, c]));
    game.continue_prompt(second).unwrap();
    assert!(game.prompt().is_none());
    game.advance(question).unwrap();
    assert!(game.question().is_none());

    game.start(
        &GameConfig {
            groups: vec![GeographicGroupId(1)],
        },
        2026,
    )
    .unwrap();
    assert_eq!(game.prompt().unwrap().municipality, first.municipality);
}

#[test]
fn historical_membership_and_subregion_geometry_are_independent() {
    let atlas = atlas();
    let [a, b, c] = [1, 2, 3].map(MunicipalityId);
    let [north, south, proposed] = [1, 2, 3].map(HistoricalRegionId);
    let mut historical = HistoricalDataset {
        version: "fixture-1".into(),
        render_bounds: atlas.render_bounds,
        regions: [
            (north, "Area Nord", Review::Approved),
            (south, "Area Sud", Review::Approved),
            (proposed, "Area Proposta", Review::Proposed),
        ]
        .into_iter()
        .map(|(id, name, review)| HistoricalRegion {
            id,
            name: name.into(),
            aliases: Vec::new(),
            parent: None,
            aggregate: false,
            source: "Fixture".into(),
            review,
        })
        .collect(),
        memberships: [
            (north, a, Review::Approved),
            (north, b, Review::Approved),
            (south, b, Review::Approved),
            (south, c, Review::Proposed),
            (proposed, c, Review::Approved),
        ]
        .into_iter()
        .map(|(region, municipality, review)| Membership {
            region,
            municipality,
            source: "Fixture".into(),
            rationale: "Overlapping fixture".into(),
            review,
        })
        .collect(),
        geometries: vec![HistoricalGeometry {
            region: south,
            geometry: guesser_core::geography::MunicipalityGeometry {
                projected_bounds: atlas.projected_bounds,
                render_bounds: atlas.render_bounds,
                svg_path: "M0 0h5v5h-5z".into(),
            },
            source: "Fixture".into(),
            method: "Synthetic square".into(),
            review: Review::Approved,
        }],
    };
    historical.regions[1].aliases.push("Campione Sud".into());
    historical.validate(&atlas).unwrap();
    let mut classic = ClassicSession::new(&atlas);
    classic
        .start_historical(&historical, &[north, south, proposed, south], 2026)
        .unwrap();
    let mut observed = BTreeSet::new();
    while let GamePhase::AwaitingAnswer(question) = classic.phase() {
        assert!(observed.insert(question.municipality));
        classic.submit(question, question.municipality).unwrap();
        classic.advance(question).unwrap();
    }
    assert_eq!(observed, BTreeSet::from([a, b]));

    let mut subregions = SubregionsSession::new(&historical);
    subregions.start(2026).unwrap();
    let RegionPhase::AwaitingAnswer(question) = subregions.phase() else {
        panic!("region question expected")
    };
    assert_eq!(question.region, south);
    assert_eq!(question.total, 1);
    assert_eq!(
        subregions.submit(question, north),
        Err(GameError::InvalidSelection)
    );
    assert_eq!(
        subregions.submit(question, proposed),
        Err(GameError::InvalidSelection)
    );
    subregions.submit(question, south).unwrap();
    assert_eq!(
        subregions.submit(question, south),
        Err(GameError::InvalidTransition)
    );
    assert!(matches!(subregions.phase(), RegionPhase::Evaluated(_, result) if result.correct));
    subregions.advance(question).unwrap();
    assert!(matches!(subregions.phase(), RegionPhase::Completed(summary) if summary.correct == 1));

    historical.regions[0].aliases.push("Area Sud".into());
    assert!(historical.validate(&atlas).is_err());
}
