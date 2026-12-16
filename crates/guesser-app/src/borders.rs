use dioxus::prelude::*;
use guesser_core::{borders::BordersSession, classic::GameConfig};

use crate::{
    classic::{AreaPicker, AtlasCredit, random_seed},
    sardinia_map::{MapInteraction, MapViewButton, SardiniaMap, stop_repeated_activation},
};

#[component]
pub fn BordersGame(seed: Option<u64>) -> Element {
    let dataset = crate::atlas();
    let mut session = use_signal(|| BordersSession::new(dataset));
    let config = use_signal(GameConfig::default);
    let mut error = use_signal(|| false);
    let mut completed = use_signal(|| false);
    let mut whole_island = use_signal(|| false);
    let game = session.read();
    let question = game.question();
    let prompt = game.prompt();
    let result = game.result();
    let active = game.neighbours().cloned().unwrap_or_else(|| {
        game.origin_pool(&config.read())
            .unwrap_or_default()
            .into_iter()
            .collect()
    });
    let has_scope = !active.is_empty();
    let found = game.found().clone();
    drop(game);
    let local_label = if question.is_some() {
        "Inquadra i confinanti"
    } else {
        "Inquadra le aree"
    };
    let origin = question.map(|question| question.origin);
    let incorrect = result.filter(|result| !result.correct);
    let on_select = prompt.filter(|_| result.is_none()).map(|prompt| {
        EventHandler::new(move |id| {
            let _ = session.write().submit(prompt, id);
        })
    });

    rsx! {
        main { class: "classic borders",
            header { class: "classic-header", h1 { "SardiniaGuesser" } p { "Modalità Confini" } }
            div { class: if question.is_some() { "classic-layout playing" } else { "classic-layout" },
                section { class: "classic-panel",
                    if let Some(question) = question {
                        p { class: "question-progress", "Partenza {question.number} di {question.total}" }
                        p { id: "borders-origin", "Da {dataset.municipality(question.origin).expect(\"origin exists\").name}" }
                        p { id: "borders-progress", role: "status", "{found.len()} di {active.len()} confinanti identificati" }
                        if let Some(prompt) = prompt {
                            p { "Individua sulla mappa" }
                            h2 { id: "borders-prompt", aria_live: "polite", "{dataset.municipality(prompt.municipality).expect(\"neighbour exists\").name}" }
                            if let Some(result) = result {
                                p { id: "borders-feedback", class: "answer-feedback", role: "status",
                                    if result.correct { "Comune identificato!" } else { "Risposta errata. La soluzione è evidenziata." }
                                }
                                button {
                                    id: "borders-continue",
                                    onmounted: move |event| async move { let _ = event.data().set_focus(true).await; },
                                    onkeydown: stop_repeated_activation,
                                    onclick: move |_| {
                                        let mut game = session.write();
                                        if game.continue_prompt(prompt).is_ok() && game.prompt().is_none()
                                            && game.advance(question).is_ok()
                                        {
                                            completed.set(game.question().is_none());
                                        }
                                    },
                                    if !result.correct { "Riprova" }
                                    else if found.len() < active.len() { "Prossimo confinante" }
                                    else if question.number == question.total { "Concludi partita" }
                                    else { "Prossimo comune di partenza" }
                                }
                            }
                        }
                        button { class: "secondary", onclick: move |_| {
                            session.set(BordersSession::new(dataset));
                            error.set(false);
                        }, "Torna alle aree" }
                    } else if completed() {
                        h2 { "Partita conclusa" }
                        button { onclick: move |_| completed.set(false), "Torna alle aree" }
                    } else {
                        h2 { id: "borders-heading", "Scegli le aree" }
                        p { "Le aree determinano i comuni di partenza. I confinanti possono trovarsi anche fuori dalle aree selezionate." }
                        AreaPicker { config, id_prefix: "borders-", heading: "borders-heading" }
                        button { id: "borders-start", disabled: config.read().groups.is_empty(), onclick: move |_| {
                            whole_island.set(false);
                            error.set(seed.or_else(random_seed).is_none_or(|seed| session.write().start(&config.read(), seed).is_err()));
                        }, "Inizia partita" }
                        if error() { p { role: "alert", "Non è stato possibile avviare la partita." } }
                    }
                }
                figure { class: "classic-map",
                    div { class: "map-panel",
                        SardiniaMap {
                            dataset, group: None, selected: None, framed: None,
                            interaction: Some(MapInteraction {
                                whole_island: whole_island(),
                                active,
                                origin,
                                found,
                                wrong: incorrect.map(|answer| answer.selected),
                                revealed: incorrect.and_then(|_| prompt.map(|prompt| prompt.municipality)),
                                on_select,
                            }),
                        }
                    }
                    if has_scope { MapViewButton { whole_island, local_label } }
                    AtlasCredit {}
                }
            }
        }
    }
}
