use guesser_core::{geography::*, historical::*, learning::*, play::*, progress::*};

#[test]
fn m3_upgrade() {
    let old = r#"{"schema":1,"settings":{"sound":false,"motion":false,"volume":27},"games":[{"id":"abc","key":{"scope":{"mode":"Classic","historical":false,"areas":[2]},"dataset":"2026","rules":1},"review":false,"date":"","millis":123,"answers":[[{"id":2,"origin":null},true]]}]}"#;
    let mut p = Profile::decode(old).unwrap();
    assert_eq!(p.settings.language, None);
    p.settings.language = Some("en".into());
    let p = Profile::decode(&p.encode()).unwrap();
    assert_eq!(p.settings.language.as_deref(), Some("en"));
    assert!(!p.settings.sound && !p.settings.motion);
    assert_eq!(p.settings.volume, 27);
    assert_eq!(p.records().values().next().unwrap().perfect, Some(123));
}

#[test]
fn replay_tracks_distinct_sessions_and_irreversible_area_goals() {
    let atlas =
        GeographicDataset::from_json(include_str!("../../../data/runtime/sardinia-2026.json"))
            .unwrap();
    let history = HistoricalDataset::from_partition_json(
        include_str!("../../../data/runtime/historical-sardinia-2026.json"),
        &atlas,
    )
    .unwrap();
    let maps = Maps {
        atlas: &atlas,
        history: &history,
    };
    let mut p = Profile::default();
    let mut scope = Scope::new(Mode::Classic);
    scope.areas.extend(atlas.groups().iter().map(|g| g.id.0));
    let mut game = Run::start(maps, scope.clone(), 42, None).unwrap().game;
    let mut edges = atlas.adjacency.as_ref().unwrap().edges().iter();
    let [a, b] = *edges.next().unwrap();
    let view = Learning::derive(maps, &p);
    assert_eq!(view.towns[&a.0].level(), Level::Unseen);
    game.key.scope.mode = Mode::Borders;
    game.answers = [(a, b), (b, a)]
        .into_iter()
        .chain(edges.take(23).map(|[a, b]| (*a, *b)))
        .map(|(a, b)| {
            (
                Target {
                    id: b.0,
                    origin: Some(a.0),
                },
                true,
            )
        })
        .collect();
    p.add(game.clone());
    let view = Learning::derive(maps, &p);
    assert_eq!(view.goals[&Goal::Pairs(25)].current, 24);
    assert_eq!(view.towns[&a.0].sessions, 1);
    assert_eq!(view.towns[&a.0].level(), Level::Recognized);
    game.key.scope = scope.clone();
    game.answers = atlas
        .municipalities()
        .iter()
        .map(|m| {
            (
                Target {
                    id: m.id.0,
                    origin: None,
                },
                true,
            )
        })
        .collect();
    for i in 1..=3 {
        game.id = i.to_string();
        game.date = format!("2026-01-0{i}");
        game.review = i > 1;
        p.add(game.clone());
    }
    let view = Learning::derive(maps, &p);
    assert!(view.areas.values().all(|c| c.mastered == c.total));
    assert!(view.regions.values().all(|r| r.attempts == 0));
    assert_eq!(view.towns[&a.0].level(), Level::Mastered);
    game.id = "miss".into();
    game.answers = vec![(
        Target {
            id: a.0,
            origin: None,
        },
        false,
    )];
    p.add(game);
    let saved = Profile::decode(&p.encode()).unwrap();
    let after = Learning::derive(maps, &saved);
    assert_eq!(after.earned(), view.earned());
    assert_eq!(after.towns[&a.0].level(), Level::Review);
    assert_eq!(after.review(maps, &scope).len(), 1);
    for historical in [false, true] {
        assert_eq!(
            after
                .areas
                .iter()
                .filter(|((h, _), c)| *h == historical && c.mastered < c.total)
                .count(),
            1
        );
    }
    assert_eq!(
        after.goals[&Goal::Towns(377)].unlocked.as_deref(),
        Some("2026-01-01")
    );
    assert_eq!(saved.records().len(), 2);
}
