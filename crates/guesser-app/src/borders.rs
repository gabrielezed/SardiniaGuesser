use std::collections::BTreeSet;

use dioxus::prelude::*;
use guesser_core::{
    borders::{BorderAnswer, BorderQuestion, BordersSession},
    classic::GameConfig,
    geography::GeographicGroupKind,
};

use crate::{
    classic::random_seed,
    sardinia_map::{MapInteraction, SardiniaMap},
};

#[component]
pub fn BordersGame(seed: Option<u64>) -> Element {
    let dataset = crate::atlas();
    let mut session = use_signal(|| BordersSession::new(dataset));
    let mut config = use_signal(GameConfig::default);
    let mut error = use_signal(|| false);
    let mut completed = use_signal(|| false);
    let question = session.read().question();
    let origin = question.map(|question| question.origin);
    let selected = session.read().selected();
    let found = session.read().found().clone();
    let revealed: BTreeSet<_> = session.read().missing_revealed().into_iter().collect();
    let mut zoomed = use_signal(|| true);

    rsx! {
        main { class: "classic borders",
            header { class: "classic-header", h1 { "SardiniaGuesser" } p { "Modalità Confini" } }
            div { class: if question.is_some() { "classic-layout playing" } else { "classic-layout" },
                section { class: "classic-panel",
                    if let Some(question) = question {
                        BorderControls { key: "{question.number}", session, question }
                        if session.read().finished() {
                            button { id: "borders-next", onclick: move |_| {
                                if session.write().advance(question).is_ok() {
                                    completed.set(session.read().question().is_none());
                                    zoomed.set(true);
                                }
                            }, if question.number == question.total { "Concludi partita" } else { "Prossimo comune" } }
                        }
                        button { class: "secondary", onclick: move |_| {
                            session.set(BordersSession::new(dataset));
                            error.set(false);
                        }, "Torna alle aree" }
                    } else if completed() {
                        h2 { "Partita conclusa" }
                        button { onclick: move |_| completed.set(false), "Torna alle aree" }
                    } else {
                        h2 { "Scegli le aree" }
                        p { "Le aree determinano i comuni di partenza. I comuni confinanti possono trovarsi anche fuori dalle aree selezionate." }
                        fieldset { aria_label: "Aree amministrative",
                            for area in dataset.groups().iter().filter(|area| area.kind != GeographicGroupKind::HistoricalArea) {
                                label { class: "area", key: "{area.id.0}",
                                    input { id: "borders-area-{area.id.0}", r#type: "checkbox",
                                        checked: config.read().groups.contains(&area.id),
                                        onchange: move |event| {
                                            let mut config = config.write();
                                            config.groups.retain(|id| *id != area.id);
                                            if event.checked() {
                                                config.groups.push(area.id);
                                            }
                                        },
                                    }
                                    "{area.name}"
                                }
                            }
                        }
                        button { id: "borders-start", disabled: config.read().groups.is_empty(), onclick: move |_| {
                            error.set(seed.or_else(random_seed).is_none_or(|seed| session.write().start(&config.read(), seed).is_err()));
                            zoomed.set(true);
                        }, "Inizia partita" }
                        if error() { p { role: "alert", "Non è stato possibile avviare la partita." } }
                    }
                }
                figure { class: "classic-map",
                    div { class: "map-panel",
                        SardiniaMap {
                            dataset,
                            group: None,
                            selected,
                            framed: origin.filter(|_| zoomed()),
                            classic: true,
                            interaction: question.map(|question| MapInteraction {
                                origin: question.origin,
                                found,
                                revealed,
                                on_select: EventHandler::new(move |id| {
                                    let _ = session.write().select(question, id);
                                }),
                            }),
                        }
                    }
                    if question.is_some() {
                        button { class: "secondary map-zoom", onclick: move |_| zoomed.toggle(),
                            if zoomed() { "Tutta la Sardegna" } else { "Centra la zona" }
                        }
                    }
                    crate::classic::AtlasCredit {}
                }
            }
        }
    }
}

#[component]
fn BorderControls(
    mut session: Signal<BordersSession<'static>>,
    question: BorderQuestion,
) -> Element {
    let dataset = crate::atlas();
    let origin = &dataset
        .municipality(question.origin)
        .expect("origin exists")
        .name;
    let selected = session.read().selected();
    let found = session.read().found().len();
    let total = session.read().target_count();
    let finished = session.read().finished();
    let revealed = session.read().missing_revealed();
    let feedback = use_signal(|| None);
    rsx! {
        p { class: "question-progress", "Comune {question.number} di {question.total}" }
        h2 { id: "borders-origin", "{origin}" }
        p { "Seleziona un comune confinante sulla mappa e scrivine il nome." }
        p { id: "borders-progress", role: "status", "{found} di {total} confinanti identificati" }
        if !finished {
            if let Some(id) = selected {
                BorderAnswerForm { key: "{id.0}", session, question, feedback }
            }
            if let Some(result) = feedback() {
                p { id: "borders-feedback", class: "answer-feedback", role: "status",
                    match result {
                        BorderAnswer::Correct => "Comune identificato!",
                        BorderAnswer::WrongMunicipality => "Il comune selezionato non confina. Riprova.",
                        BorderAnswer::WrongName => "Il nome non corrisponde. Riprova.",
                        BorderAnswer::AlreadyFound => "Hai già identificato questo comune.",
                    }
                }
            }
            button { id: "borders-reveal", class: "secondary", onclick: move |_| { let _ = session.write().reveal(question); }, "Mostra i comuni mancanti" }
        } else if !revealed.is_empty() {
            h3 { "Comuni mancanti" }
            ul { id: "borders-revealed",
                for id in revealed {
                    li { "{dataset.municipality(id).expect(\"neighbour exists\").name}" }
                }
            }
        } else {
            p { "Hai identificato tutti i confinanti." }
        }
    }
}

#[component]
fn BorderAnswerForm(
    mut session: Signal<BordersSession<'static>>,
    question: BorderQuestion,
    mut feedback: Signal<Option<BorderAnswer>>,
) -> Element {
    let mut answer = use_signal(String::new);
    rsx! {
        form {
            onsubmit: move |event| {
                event.prevent_default();
                if let Ok(result) = session.write().submit(question, &answer.read()) {
                    feedback.set(Some(result));
                }
            },
            onkeydown: crate::classic::suppress_repeated_enter,
            label { r#for: "border-answer", "Nome del comune selezionato" }
            input {
                id: "border-answer",
                r#type: "text",
                value: "{answer}",
                autocomplete: "off",
                "autocorrect": "off",
                autocapitalize: "none",
                spellcheck: "false",
                "enterkeyhint": "go",
                oninput: move |event| { answer.set(event.value()); feedback.set(None); },
            }
            button { r#type: "submit", disabled: answer.read().trim().is_empty(), "Conferma" }
        }
    }
}
