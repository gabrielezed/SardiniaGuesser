use guesser_core::{
    geography::GeographicDataset, historical::HistoricalDataset, play::*, progress::*,
};

#[test]
fn historical_borders_preserve_graph_and_score_each_pair_once() {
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
    let mut scope = Scope::new(Mode::Borders);
    scope.historical = true;
    let areas: Vec<_> = history.membership_groups().take(2).map(|r| r.id).collect();
    scope.areas.extend(areas.iter().map(|a| a.0));
    let graph = atlas.adjacency.as_ref().unwrap().index();
    let members = history.union_members(&areas);
    let expected: usize = members
        .iter()
        .filter_map(|m| graph.get(m))
        .map(|n| n.len())
        .sum();
    let mut run = Run::start(maps, scope.clone(), 123, None).unwrap();
    assert_eq!(run.total, expected);
    let mut outside = false;
    while let Some(p) = run.prompt() {
        let (active, found) = run.choices();
        let origin = guesser_core::geography::MunicipalityId(p.target.origin.unwrap());
        assert!(members.contains(&origin));
        assert_eq!(active, graph[&origin]);
        outside |= !members.contains(&guesser_core::geography::MunicipalityId(p.target.id));
        let mut current = p;
        if run.game.errors().is_empty()
            && let Some(wrong) = active.difference(&found).find(|m| m.0 != p.target.id)
        {
            for _ in 0..2 {
                assert!(!run.submit(current, wrong.0).unwrap());
                assert!(run.submit(current, p.target.id).is_err());
                run.advance(run.prompt().unwrap()).unwrap();
                current = run.prompt().unwrap();
                assert!(current.retry);
            }
        }
        run.submit(current, p.target.id).unwrap();
        run.advance(run.prompt().unwrap()).unwrap();
    }
    assert!(outside);
    assert_eq!(
        run.game.score(),
        Score {
            evaluated: expected,
            correct: expected - 1,
            best: expected - 1,
            streak: expected - 1
        }
    );
    let errors = run.game.errors();
    let review = Run::start(maps, scope, 42, Some(&errors)).unwrap();
    assert_eq!(review.total, 1);
    assert!(errors.contains(&review.prompt().unwrap().target));
    assert!(review.choices().0.len() > 1);
}

#[test]
fn records_round_trip_and_separate_incompatible_sessions() {
    let mut p = Profile::default();
    let mut scope = Scope::new(Mode::Classic);
    scope.areas.extend([2, 1, 1]);
    let mut g = Game {
        id: "a".into(),
        key: RecordKey {
            scope,
            dataset: "2026".into(),
            rules: 1,
        },
        review: false,
        date: "2026-12-17".into(),
        millis: 1234,
        answers: [true, false, true, true]
            .into_iter()
            .enumerate()
            .map(|(i, ok)| {
                (
                    Target {
                        origin: None,
                        id: i as u32,
                    },
                    ok,
                )
            })
            .collect(),
    };
    assert_eq!(g.score().points(), 300);
    assert_eq!(g.score().best, 2);
    assert!(p.add(g.clone()));
    assert!(!p.add(g.clone()));
    g.id = "b".into();
    g.key.scope.areas = [1, 2].into();
    g.millis = 900;
    assert!(p.add(g.clone()));
    g.id = "c".into();
    g.review = true;
    g.answers[1].1 = true;
    assert!(!p.add(g.clone()));
    let best = p.records()[&g.key];
    assert_eq!((best.time, best.perfect, best.accuracy), (900, None, 75.));
    g.id = "d".into();
    g.review = false;
    g.millis = 3000;
    assert!(p.add(g.clone()));
    assert_eq!(p.records()[&g.key].perfect, Some(3000));
    g.id = "e".into();
    g.key.rules += 1;
    p.add(g.clone());
    g.id = "f".into();
    g.key.dataset = "2027".into();
    p.add(g.clone());
    g.id = "g".into();
    g.key.scope.areas.insert(3);
    p.add(g);
    p.settings.volume = 20;
    let raw = p.encode();
    let loaded = Profile::decode(&raw).unwrap();
    assert_eq!(loaded.records().len(), 4);
    assert_eq!(loaded.games.len(), 7);
    assert_eq!(loaded.settings.volume, 20);
    assert_eq!(loaded.recognized(false, "2026").len(), 4);
    assert!(Profile::decode("bad").is_none());
    assert!(Profile::decode(&raw.replace("\"schema\":1", "\"schema\":2")).is_none());
}
