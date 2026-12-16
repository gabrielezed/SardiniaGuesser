use dioxus::prelude::*;
use guesser_core::{
    classic::{AnswerResult, ClassicSession, GameConfig, GamePhase, Question},
    geography::GeographicGroupKind,
    historical::HistoricalRegionId,
};

use crate::{modes::HistoricalSource, sardinia_map::SardiniaMap};

#[component]
pub fn ClassicGame(seed: Option<u64>, historical: Option<HistoricalSource>) -> Element {
    let dataset = crate::atlas();
    let mut session = use_signal(|| ClassicSession::new(dataset));
    let mut regions = use_signal(Vec::<HistoricalRegionId>::new);
    let mut config = use_signal(GameConfig::default);
    let mut error = use_signal(|| false);
    let areas: Vec<_> = dataset
        .groups()
        .iter()
        .filter(|area| area.kind != GeographicGroupKind::HistoricalArea)
        .collect();
    let all_selected = config.read().groups.len() == areas.len();
    let historical_active = historical.is_some();
    let empty = if historical_active {
        regions.read().is_empty()
    } else {
        config.read().groups.is_empty()
    };
    let phase = session.read().phase();
    let start = move |_| {
        if !matches!(
            session.read().phase(),
            GamePhase::Configuration | GamePhase::Completed(_)
        ) {
            return;
        }
        let seed = seed.or_else(random_seed);
        error.set(seed.is_none_or(|seed| {
            match historical {
                Some(data) => session
                    .write()
                    .start_historical(data.0, &regions.read(), seed)
                    .is_err(),
                None => session.write().start(&config.read(), seed).is_err(),
            }
        }));
    };
    let mut configure = move |clear: bool| {
        session.write().configure();
        error.set(false);
        if clear {
            config.set(GameConfig::default());
            regions.set(Vec::new());
        }
    };
    let target = match phase {
        GamePhase::AwaitingAnswer(question) | GamePhase::AnswerEvaluated(question, _) => {
            Some(question.municipality)
        }
        _ => None,
    };

    rsx! {
        main { class: "classic",
            header { class: "classic-header",
                h1 { "SardiniaGuesser" }
                p { if historical_active { "Modalità storica" } else { "Modalità classica" } }
            }
            div { class: if target.is_some() { "classic-layout playing" } else { "classic-layout" },
                section { class: "classic-panel", aria_labelledby: "classic-heading",
                    match phase {
                        GamePhase::Configuration => rsx! {
                            h2 { id: "classic-heading", "Scegli le aree" }
                            if let Some(historical) = historical {
                                p { "Seleziona le subregioni storiche da ripassare." }
                                fieldset { aria_labelledby: "classic-heading",
                                    for area in historical.0.membership_groups() {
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
                            fieldset { aria_labelledby: "classic-heading",
                                label { class: "area area-all",
                                    input {
                                        id: "all-areas",
                                        r#type: "checkbox",
                                        checked: all_selected,
                                        onchange: move |event| {
                                            let groups = if event.checked() {
                                                areas.iter().map(|area| area.id).collect()
                                            } else {
                                                Vec::new()
                                            };
                                            config.set(GameConfig { groups });
                                        },
                                    }
                                    "Tutta la Sardegna"
                                }
                                for area in dataset.groups().iter().filter(|area| area.kind != GeographicGroupKind::HistoricalArea) {
                                    label { class: "area", key: "{area.id.0}",
                                        input {
                                            id: "area-{area.id.0}",
                                            r#type: "checkbox",
                                            checked: config.read().groups.contains(&area.id),
                                            onchange: move |event| {
    let mut config = config.write();
                                                config.groups.retain(|id| *id != area.id);
                                                if event.checked() {
                                                    config.groups.push(area.id);
                                                }
                                            }
                                        }
                                        "{area.name}"
                                    }
                                }
                            }
                            }
                            button { id: "start-game", disabled: empty, onclick: start,
                                "Inizia partita"
                            }
                        },
                        GamePhase::AwaitingAnswer(question) | GamePhase::AnswerEvaluated(question, _) => {
                            let result = match phase {
                                GamePhase::AnswerEvaluated(_, result) => Some(result),
                                _ => None,
                            };
                            rsx! {
                                QuestionControls { key: "{question.number}", session, question, result }
                                button { id: "back-to-areas", class: "secondary", onclick: move |_| configure(false), "Torna alle aree" }
                            }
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
                    if error() {
                        p { role: "alert", "Non è stato possibile avviare la partita. Riprova." }
                    }
                }
                figure { class: "classic-map",
                    div { class: "map-panel",
                        SardiniaMap { dataset, group: None, selected: target, framed: target, classic: true }
                    }
                    AtlasCredit {}
                }
            }
        }
    }
}

#[component]
fn QuestionControls(
    mut session: Signal<ClassicSession<'static>>,
    question: Question,
    result: Option<AnswerResult<'static>>,
) -> Element {
    let mut answer = use_signal(String::new);
    let Question { number, total, .. } = question;
    rsx! {
        p { class: "question-progress", "Comune {number} di {total}" }
        h2 { id: "classic-heading", "Qual è questo comune?" }
        form {
                onsubmit: move |event| {
                    event.prevent_default();
                    let _ = session.write().submit(question, &answer.read());
                },
                onkeydown: suppress_repeated_enter,
                label { r#for: "answer", "Nome del comune" }
                input {
                    id: "answer",
                    r#type: "text",
                    autocomplete: "off",
                    "autocorrect": "off",
                    autocapitalize: "none",
                    spellcheck: "false",
                    "enterkeyhint": "go",
                    readonly: result.is_some(),
                    value: "{answer}",
                    oninput: move |event| answer.set(event.value()),
                    onmounted: move |event| async move { let _ = event.data().set_focus(true).await; },
                }
            div { class: "answer-actions",
                button {
                    class: if result.is_some() { "submitted" } else { "" },
                    r#type: "submit",
                    disabled: result.is_some() || answer.read().trim().is_empty(),
                    "Conferma"
                }
                if result.is_some() {
                    button {
                        id: "next-question",
                        r#type: "button",
                        onmounted: move |event| async move { let _ = event.data().set_focus(true).await; },
                        onclick: move |_| { let _ = session.write().advance(question); },
                        if number == total { "Concludi partita" } else { "Prossimo comune" }
                    }
                }
            }
        }
        if let Some(result) = result {
            div { id: "answer-feedback", class: "answer-feedback", role: "status",
                if result.correct {
                    strong { "Risposta corretta!" }
                } else {
                    "Il comune è "
                    strong { "{result.official_name}" }
                    "."
                }
            }
        }
    }
}

pub(crate) fn suppress_repeated_enter(event: KeyboardEvent) {
    if event.key() == Key::Enter && event.is_auto_repeating() {
        event.prevent_default();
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
