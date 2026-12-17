use guesser_core::{backup::Backup, geography::*, historical::*, play::*, progress::*};

#[test]
fn transfer_complete_games_and_legacy_profiles() {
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
    let mut profile = Profile::default();
    for (i, mode) in [
        Mode::Historical,
        Mode::Borders,
        Mode::Classic,
        Mode::Subregions,
    ]
    .into_iter()
    .enumerate()
    {
        let mut scope = Scope::new(mode);
        if mode != Mode::Subregions {
            scope.areas.insert(if scope.historical { 34 } else { 1 });
        }
        let mut run = Run::start(maps, scope, i as u64, None).unwrap();
        while let Some(p) = run.prompt() {
            run.submit(p, p.target.id).unwrap();
            run.advance(run.prompt().unwrap()).unwrap();
        }
        profile.add(run.game);
    }
    assert_eq!(profile.records().len(), 4);
    let legacy = profile
        .encode()
        .replace("\"tutorial_seen\":false,", "")
        .replace(",\"language\":null", "");
    assert_eq!(
        Backup::parse(&legacy, maps)
            .unwrap()
            .profile
            .records()
            .len(),
        4
    );
    profile.settings.language = Some("en".into());
    let m4 = profile.encode().replace("\"tutorial_seen\":false,", "");
    assert_eq!(
        Backup::parse(&m4, maps)
            .unwrap()
            .profile
            .settings
            .language
            .as_deref(),
        Some("en")
    );
    let mut backup = Backup {
        profile,
        exported_at: "2026-12-17T14:00:00.000Z".into(),
        dataset: maps.version(),
    };
    let raw = backup.encode();
    assert_eq!(Backup::parse(&raw, maps).unwrap().encode(), raw);
    for bad in [
        "{".into(),
        raw.replace("2026-12-17", "2026-02-31"),
        raw.replace("\"schema\":1", "\"schema\":2"),
        raw.replace("\"rules\":1", "\"rules\":9"),
        raw.replace("0000000000000001", "0000000000000000"),
        raw.replace("\"volume\":45", "\"volume\":120"),
    ] {
        assert!(Backup::parse(&bad, maps).is_none());
    }
    backup.profile.games[0].answers[0].0.id = u32::MAX;
    assert!(Backup::parse(&backup.encode(), maps).is_none());
}
