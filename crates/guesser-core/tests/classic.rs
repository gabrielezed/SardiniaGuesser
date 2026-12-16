use std::{collections::BTreeSet, sync::LazyLock};

use guesser_core::{
    classic::{
        AnswerResult, ClassicSession, GameConfig, GameError, GamePhase, Question, SessionSummary,
    },
    geography::{
        GeographicDataset, GeographicGroup, GeographicGroupId, GeographicGroupKind, MunicipalityId,
    },
};

static ATLAS: LazyLock<GeographicDataset> = LazyLock::new(fresh_atlas);

fn fresh_atlas() -> GeographicDataset {
    GeographicDataset::from_json(include_str!("../../../data/runtime/sardinia-2026.json")).unwrap()
}

fn config(ids: &[u32]) -> GameConfig {
    GameConfig {
        groups: ids.iter().copied().map(GeographicGroupId).collect(),
    }
}

fn current(session: &ClassicSession<'_>) -> Question {
    let GamePhase::AwaitingAnswer(question) = session.phase() else {
        panic!("expected an unanswered question, got {:?}", session.phase());
    };
    question
}

fn play(atlas: &GeographicDataset, config: &GameConfig, seed: u64) -> Vec<MunicipalityId> {
    let mut session = ClassicSession::new(atlas);
    session.start(config, seed).unwrap();
    let mut seen = BTreeSet::new();
    let mut order = Vec::new();
    let expected: BTreeSet<_> = atlas
        .union_members(&config.groups)
        .iter()
        .map(|item| item.id)
        .collect();
    while let GamePhase::AwaitingAnswer(question) = session.phase() {
        assert!(seen.insert(question.municipality), "municipality repeated");
        order.push(question.municipality);
        assert_eq!(question.number, order.len());
        assert_eq!(question.total, expected.len());
        session.submit(question, question.municipality).unwrap();
        assert_eq!(
            session.phase(),
            GamePhase::AnswerEvaluated(
                question,
                AnswerResult {
                    correct: true,
                    selected: question.municipality
                }
            )
        );
        session.advance(question).unwrap();
    }
    assert_eq!(seen, expected);
    assert_eq!(
        session.phase(),
        GamePhase::Completed(SessionSummary {
            correct: expected.len(),
            evaluated: expected.len()
        })
    );
    order
}

#[test]
fn empty_and_unknown_selection_leave_configuration_intact() {
    let mut session = ClassicSession::new(&ATLAS);
    assert_eq!(session.start(&config(&[]), 4), Err(GameError::EmptyPool));
    assert_eq!(
        session.start(&config(&[1, 999]), 4),
        Err(GameError::UnknownGroup(GeographicGroupId(999)))
    );
    assert_eq!(session.phase(), GamePhase::Configuration);
}

#[test]
fn seeded_sessions_sample_the_union_without_repetition() {
    assert_eq!(play(&ATLAS, &config(&[7]), 4).len(), 66);
    let groups = config(&[7, 1]);
    let order = play(&ATLAS, &groups, 2026);
    assert_eq!(order, play(&ATLAS, &config(&[1, 7, 1]), 2026));
    assert_ne!(order, play(&ATLAS, &groups, 2027));

    let mut session = ClassicSession::new(&ATLAS);
    let first_choices: BTreeSet<_> = (0..32)
        .map(|seed| {
            session.configure();
            session.start(&groups, seed).unwrap();
            current(&session).municipality
        })
        .collect();
    assert!(first_choices.len() > 20);
}

#[test]
fn administrative_and_synthetic_historical_groups_share_one_pool() {
    let mut atlas = fresh_atlas();
    for group in [101, 102] {
        atlas.groups.push(GeographicGroup {
            id: GeographicGroupId(group),
            kind: GeographicGroupKind::HistoricalArea,
            name: format!("Synthetic area {group}"),
            istat_code: None,
            source: "Test fixture".into(),
        });
    }
    atlas.municipalities[0].historical_groups = config(&[101, 102]).groups;
    atlas.municipalities[100].historical_groups = config(&[102]).groups;
    atlas.validate().unwrap();
    let only_one = play(&atlas, &config(&[101]), 0);
    assert_eq!(only_one, [atlas.municipalities[0].id]);
    assert_eq!(play(&atlas, &config(&[7, 101, 102]), 0).len(), 67);
}

#[test]
fn complete_administrative_atlas_is_playable() {
    let groups = GameConfig {
        groups: ATLAS.groups().iter().map(|item| item.id).collect(),
    };
    assert_eq!(play(&ATLAS, &groups, 2026).len(), 377);
}

#[test]
fn submit_and_advance_require_the_current_question_and_phase() {
    let mut session = ClassicSession::new(&ATLAS);
    let groups = config(&[7]);
    session.start(&groups, 2026).unwrap();
    let first = current(&session);
    assert_eq!(
        session.start(&groups, 2026),
        Err(GameError::InvalidTransition)
    );
    assert_eq!(session.advance(first), Err(GameError::InvalidTransition));
    assert_eq!(
        session.submit(first, MunicipalityId(u32::MAX)),
        Err(GameError::InvalidSelection)
    );
    assert_eq!(current(&session), first);
    let wrong = *session
        .active_pool()
        .iter()
        .find(|&&id| id != first.municipality)
        .unwrap();
    let outside = ATLAS
        .municipalities()
        .iter()
        .find(|item| !session.active_pool().contains(&item.id))
        .unwrap()
        .id;
    assert_eq!(
        session.submit(first, outside),
        Err(GameError::InvalidSelection)
    );
    session.submit(first, wrong).unwrap();
    assert_eq!(
        session.phase(),
        GamePhase::AnswerEvaluated(
            first,
            AnswerResult {
                correct: false,
                selected: wrong
            }
        )
    );
    assert_eq!(
        session.submit(first, wrong),
        Err(GameError::InvalidTransition)
    );
    session.advance(first).unwrap();
    assert_eq!(session.advance(first), Err(GameError::InvalidTransition));
    assert_eq!(
        session.submit(first, wrong),
        Err(GameError::InvalidTransition)
    );
    assert_eq!(current(&session).number, 2);
    session.configure();
    assert_eq!(session.phase(), GamePhase::Configuration);
    session.start(&groups, 2026).unwrap();
    assert_eq!(current(&session), first);
}

#[test]
fn exact_ids_score_independently_of_display_names() {
    for (name, correct) in [
        ("Trinità d'Agultu e Vignola", true),
        ("Quartu Sant'Elena", false),
        ("Loiri Porto San Paolo", true),
        ("Nughedu San Nicolò", false),
        ("Pula", false),
        ("Ulassai", true),
    ] {
        let target = ATLAS
            .municipalities()
            .iter()
            .find(|item| item.name == name)
            .unwrap();
        let other = ATLAS
            .municipalities()
            .iter()
            .find(|item| {
                item.id != target.id && item.administrative_group == target.administrative_group
            })
            .unwrap();
        let mut atlas = fresh_atlas();
        atlas
            .municipalities
            .retain(|item| [target.id, other.id].contains(&item.id));
        atlas.adjacency = Some(Default::default());
        atlas.validate().unwrap();
        let groups = GameConfig {
            groups: vec![target.administrative_group],
        };
        let mut session = ClassicSession::new(&atlas);
        session.start(&groups, 2026).unwrap();
        let mut expected = 0;
        while let GamePhase::AwaitingAnswer(question) = session.phase() {
            let selected = if correct || question.municipality != target.id {
                question.municipality
            } else {
                other.id
            };
            let matched = selected == question.municipality;
            expected += usize::from(matched);
            session.submit(question, selected).unwrap();
            assert_eq!(
                session.phase(),
                GamePhase::AnswerEvaluated(
                    question,
                    AnswerResult {
                        correct: matched,
                        selected
                    }
                )
            );
            session.advance(question).unwrap();
        }
        assert_eq!(expected, if correct { 2 } else { 1 });
        assert_eq!(
            session.phase(),
            GamePhase::Completed(SessionSummary {
                correct: expected,
                evaluated: 2
            })
        );
    }
}
