use std::collections::BTreeSet;

use guesser_core::{
    adjacency::Adjacency,
    answer::normalize_answer,
    borders::{BorderAnswer, BordersSession},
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
fn atlas_names_are_unambiguous_and_legacy_schema_still_loads() {
    let mut atlas = atlas();
    let names: BTreeSet<_> = atlas
        .municipalities()
        .iter()
        .map(|item| normalize_answer(&item.name))
        .collect();
    assert_eq!(names.len(), 377);
    atlas.schema_version = 1;
    atlas.adjacency = None;
    GeographicDataset::from_json(&serde_json::to_string(&atlas).unwrap()).unwrap();
    atlas.municipalities[0].name = "MonteleoneRoccaDoria".into();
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
    assert_eq!(game.target_count(), 2);
    assert_eq!(game.advance(question), Err(GameError::InvalidTransition));
    assert_eq!(game.select(question, a), Err(GameError::InvalidTransition));
    game.select(question, isolated).unwrap();
    assert_eq!(
        game.submit(question, &atlas.municipality(isolated).unwrap().name),
        Ok(BorderAnswer::WrongMunicipality)
    );
    game.select(question, b).unwrap();
    assert_eq!(game.submit(question, "’ "), Err(GameError::EmptyAnswer));
    assert_eq!(
        game.submit(question, &atlas.municipality(c).unwrap().name),
        Ok(BorderAnswer::WrongName)
    );
    assert_eq!(
        game.submit(question, &atlas.municipality(b).unwrap().name),
        Ok(BorderAnswer::Correct)
    );
    assert_eq!(game.found().len(), 1);
    game.select(question, b).unwrap();
    assert_eq!(
        game.submit(question, &atlas.municipality(b).unwrap().name),
        Ok(BorderAnswer::AlreadyFound)
    );
    game.select(question, c).unwrap();
    assert_eq!(
        game.submit(question, &atlas.municipality(c).unwrap().name),
        Ok(BorderAnswer::Correct)
    );
    assert!(game.finished());
    assert!(game.missing_revealed().is_empty());
    game.advance(question).unwrap();
    assert!(game.question().is_none());

    game.start(
        &GameConfig {
            groups: vec![GeographicGroupId(1)],
        },
        2026,
    )
    .unwrap();
    let question = game.question().unwrap();
    assert!(game.missing_revealed().is_empty());
    game.reveal(question).unwrap();
    assert_eq!(game.missing_revealed(), [b, c]);
    assert!(game.finished());
    game.advance(question).unwrap();
    assert!(game.question().is_none());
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
        classic
            .submit(
                question,
                &atlas.municipality(question.municipality).unwrap().name,
            )
            .unwrap();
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
    subregions.submit(question, "CampioneSud").unwrap();
    assert!(matches!(subregions.phase(), RegionPhase::Evaluated(_, result) if result.correct));
    subregions.advance(question).unwrap();
    assert!(matches!(subregions.phase(), RegionPhase::Completed(summary) if summary.correct == 1));

    historical.regions[0].aliases.push("AreaSud".into());
    assert!(historical.validate(&atlas).is_err());
}
