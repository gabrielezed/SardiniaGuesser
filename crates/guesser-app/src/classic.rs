use std::collections::BTreeSet;

use dioxus::prelude::*;
use guesser_core::{
    classic::{AnswerResult, ClassicSession, GameConfig, GamePhase, Question},
    geography::{GeographicGroupKind, MunicipalityId},
    historical::HistoricalRegionId,
};

use crate::{
    modes::{HistoricalNote, HistoricalSource},
    sardinia_map::{MapInteraction, MapViewButton, SardiniaMap, stop_repeated_activation},
};

#[component]
pub fn ClassicGame(seed: Option<u64>, historical: Option<HistoricalSource>) -> Element {
    let dataset = crate::atlas();
    let mut session = use_signal(|| ClassicSession::new(dataset));
    let mut regions = use_signal(Vec::<HistoricalRegionId>::new);
    let mut config = use_signal(GameConfig::default);
    let mut error = use_signal(|| false);
    let mut whole_island = use_signal(|| false);
    let phase = session.read().phase();
    let (question, result) = match phase {
        GamePhase::AwaitingAnswer(question) => (Some(question), None),
        GamePhase::AnswerEvaluated(question, result) => (Some(question), Some(result)),
        _ => (None, None),
    };
    let active = if question.is_some() {
        session.read().active_pool().clone()
    } else {
        match historical {
            Some(data) => data.dataset.union_members(&regions.read()),
            None => dataset
                .union_members(&config.read().groups)
                .iter()
                .map(|item| item.id)
                .collect(),
        }
    };
    let no_scope = active.is_empty();
    let on_select = question.filter(|_| result.is_none()).map(|question| {
        EventHandler::new(move |id| {
            let _ = session.write().submit(question, id);
        })
    });
    let start = move |_| {
        if !matches!(
            session.read().phase(),
            GamePhase::Configuration | GamePhase::Completed(_)
        ) {
            return;
        }
        let failed = seed
            .or_else(random_seed)
            .is_none_or(|seed| match historical {
                Some(data) => session
                    .write()
                    .start_historical(data.dataset, &regions.read(), seed)
                    .is_err(),
                None => session.write().start(&config.read(), seed).is_err(),
            });
        whole_island.set(false);
        error.set(failed);
    };
    let mut configure = move |clear: bool| {
        session.write().configure();
        error.set(false);
        if clear {
            config.set(GameConfig::default());
            regions.set(Vec::new());
        }
    };

    rsx! {
        main { class: "classic",
            header { class: "classic-header",
                h1 { "SardiniaGuesser" }
                p {
                    if historical.is_some_and(|source| source.demo) { "Storica · dati dimostrativi" }
                    else if historical.is_some() { "Modalità Storica" }
                    else { "Modalità Classica" }
                }
            }
            div { class: if question.is_some() { "classic-layout playing" } else { "classic-layout" },
                section { class: "classic-panel", aria_labelledby: "classic-heading",
                    match phase {
                        GamePhase::Configuration => rsx! {
                            h2 { id: "classic-heading", "Scegli le aree" }
                            if let Some(historical) = historical {
                                p { "Seleziona le subregioni storiche da ripassare." }
                                fieldset { class: "historical-areas", aria_labelledby: "classic-heading",
                                    for area in historical.dataset.membership_groups() {
                                        label { class: "area", key: "{area.id.0}",
                                            input { id: "historical-area-{area.id.0}", r#type: "checkbox",
                                                checked: regions.read().contains(&area.id),
                                                onchange: move |event| {
                                                    regions.write().retain(|id| *id != area.id);
                                                    if event.checked() { regions.write().push(area.id); }
                                                },
                                            }
                                            "{area.name}"
                                        }
                                    }
                                }
                            } else {
                                p { "Seleziona le province e le città metropolitane da ripassare." }
                                AreaPicker { config, id_prefix: "", heading: "classic-heading" }
                            }
                            button { id: "start-game", disabled: no_scope, onclick: start, "Inizia partita" }
                        },
                        GamePhase::AwaitingAnswer(question) | GamePhase::AnswerEvaluated(question, _) => rsx! {
                            QuestionControls { key: "{question.number}", session, question, result }
                            button { id: "back-to-areas", class: "secondary", onclick: move |_| configure(false), "Torna alle aree" }
                        },
                        GamePhase::Completed(summary) => rsx! {
                            h2 { id: "classic-heading", tabindex: "-1",
                                onmounted: move |event| async move { let _ = event.data().set_focus(true).await; },
                                "Partita conclusa"
                            }
                            p { "{summary.correct} risposte corrette su {summary.evaluated}." }
                            button { id: "repeat-areas", onclick: start, "Rigioca con le stesse aree" }
                            button { class: "secondary", onclick: move |_| configure(true), "Nuova partita" }
                            button { class: "secondary", onclick: move |_| configure(false), "Torna alle aree" }
                        },
                    }
                    if error() { p { role: "alert", "Non è stato possibile avviare la partita. Riprova." } }
                }
                figure { class: "classic-map",
                    div { class: "map-panel",
                        SardiniaMap {
                            dataset, group: None, selected: None, framed: None,
                            interaction: Some(MapInteraction {
                                whole_island: whole_island(),
                                active,
                                origin: None,
                                found: result.filter(|result| result.correct).map_or_else(BTreeSet::new, |result| BTreeSet::from([result.selected])),
                                wrong: result.filter(|result| !result.correct).map(|result| result.selected),
                                revealed: result.filter(|result| !result.correct).and_then(|_| question.map(|question| question.municipality)),
                                on_select,
                            }),
                        }
                    }
                    if !no_scope { MapViewButton { whole_island, local_label: "Inquadra le aree" } }
                    if historical.is_some_and(|source| !source.demo) { HistoricalNote {} }
                    AtlasCredit {}
                }
            }
        }
    }
}

#[component]
pub(crate) fn AreaPicker(
    mut config: Signal<GameConfig>,
    id_prefix: &'static str,
    heading: &'static str,
) -> Element {
    let areas = || {
        crate::atlas()
            .groups()
            .iter()
            .filter(|area| area.kind != GeographicGroupKind::HistoricalArea)
    };
    let all_selected = config.read().groups.len() == areas().count();
    rsx! {
        fieldset { aria_labelledby: heading,
            label { class: "area area-all",
                input { id: "{id_prefix}all-areas", r#type: "checkbox", checked: all_selected,
                    onchange: move |event| {
                        let groups = if event.checked() { areas().map(|area| area.id).collect() } else { Vec::new() };
                        config.set(GameConfig { groups });
                    },
                }
                "Tutta la Sardegna"
            }
            for area in areas() {
                label { class: "area", key: "{area.id.0}",
                    input { id: "{id_prefix}area-{area.id.0}", r#type: "checkbox",
                        checked: config.read().groups.contains(&area.id),
                        onchange: move |event| {
                            let mut config = config.write();
                            config.groups.retain(|id| *id != area.id);
                            if event.checked() { config.groups.push(area.id); }
                        },
                    }
                    "{area.name}"
                }
            }
        }
    }
}

#[component]
fn QuestionControls(
    mut session: Signal<ClassicSession<'static>>,
    question: Question,
    result: Option<AnswerResult<MunicipalityId>>,
) -> Element {
    let Question {
        number,
        total,
        municipality,
    } = question;
    let name = &crate::atlas()
        .municipality(municipality)
        .expect("target belongs to the atlas")
        .name;
    rsx! {
        p { class: "question-progress", "Comune {number} di {total}" }
        p { "Individua sulla mappa" }
        h2 { id: "classic-heading", tabindex: "-1",
            onmounted: move |event| async move { let _ = event.data().set_focus(true).await; },
            "{name}"
        }
        if let Some(result) = result {
            p { id: "answer-feedback", class: "answer-feedback", role: "status",
                if result.correct { "Risposta corretta!" } else { "Risposta errata. La soluzione è evidenziata." }
            }
            button {
                id: "next-question",
                onmounted: move |event| async move { let _ = event.data().set_focus(true).await; },
                onkeydown: stop_repeated_activation,
                onclick: move |_| { let _ = session.write().advance(question); },
                if number == total { "Concludi partita" } else { "Prossimo comune" }
            }
        }
    }
}

pub(crate) fn random_seed() -> Option<u64> {
    let mut bytes = [0; 8];
    getrandom::getrandom(&mut bytes).ok()?;
    Some(u64::from_le_bytes(bytes))
}

#[component]
pub fn AtlasCredit() -> Element {
    let dataset = crate::atlas();
    rsx! {
        figcaption {
            "Confini e denominazioni "
            a { href: "https://www.istat.it/notizia/confini-delle-unita-amministrative-a-fini-statistici-al-1-gennaio-2018-2/", "ISTAT" }
            " · 1 gennaio 2026 · "
            a { href: "{dataset.provenance.license_url}", "CC BY 4.0" }
            " · Adattamento SardiniaGuesser"
        }
    }
}
