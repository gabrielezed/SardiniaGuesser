use dioxus::prelude::*;
use guesser_core::subregions::{RegionPhase, SubregionsSession};

use crate::{
    classic::{AtlasCredit, random_seed},
    modes::{HistoricalNote, HistoricalSource},
    sardinia_map::{
        MapViewButton, choice_class, padded, presses_map_option, stop_repeated_activation,
        svg_bounds,
    },
};

#[component]
pub fn SubregionsGame(geography: HistoricalSource, seed: Option<u64>) -> Element {
    let demo = geography.demo;
    let geography = geography.dataset;
    let mut session = use_signal(|| SubregionsSession::new(geography));
    let whole_island = use_signal(|| false);
    let mut error = use_signal(|| false);
    let (question, result, summary) = match session.read().phase() {
        RegionPhase::Configuration => (None, None, None),
        RegionPhase::AwaitingAnswer(question) => (Some(question), None, None),
        RegionPhase::Evaluated(question, result) => (Some(question), Some(result), None),
        RegionPhase::Completed(summary) => (None, None, Some(summary)),
    };
    let choices: Vec<_> = geography
        .approved_regions()
        .filter_map(|region| Some((region, geography.geometry(region.id)?)))
        .collect();
    let frame = if demo && question.is_some() && !whole_island() {
        choices
            .iter()
            .map(|(_, geometry)| geometry.render_bounds)
            .reduce(guesser_core::geography::BoundingBox::union)
            .unwrap_or(geography.render_bounds)
    } else {
        geography.render_bounds
    };
    let view_box = svg_bounds(padded(frame));
    let name = question
        .and_then(|question| geography.region(question.region))
        .map(|region| region.name.as_str());
    let awaiting = question.filter(|_| result.is_none());

    rsx! {
        main { class: "classic",
            header { class: "classic-header",
                h1 { "SardiniaGuesser" }
                p { if demo { "Subregioni · dati dimostrativi" } else { "Modalità Subregioni" } }
            }
            div { class: if question.is_some() { "classic-layout playing" } else { "classic-layout" },
                section { class: "classic-panel",
                    if let Some(question) = question {
                        p { class: "question-progress", "Subregione {question.number} di {question.total}" }
                        p { "Individua sulla mappa" }
                        h2 { id: "region-prompt", "{name.unwrap_or_default()}" }
                        if let Some(result) = result {
                            p { id: "region-feedback", class: "answer-feedback", role: "status",
                                if result.correct { "Risposta corretta!" } else { "Risposta errata. La soluzione è evidenziata." }
                            }
                            button {
                                id: "region-next",
                                onmounted: move |event| async move { let _ = event.data().set_focus(true).await; },
                                onkeydown: stop_repeated_activation,
                                onclick: move |_| { let _ = session.write().advance(question); },
                                if question.number == question.total { "Concludi partita" } else { "Prossima subregione" }
                            }
                        }
                    } else {
                        if let Some(summary) = summary {
                            h2 { "Partita conclusa" }
                            p { "{summary.correct} risposte corrette su {summary.evaluated}." }
                        } else {
                            h2 { "Trova le subregioni" }
                        }
                        button { id: "region-start", onclick: move |_| {
                            error.set(seed.or_else(random_seed).is_none_or(|seed| session.write().start(seed).is_err()));
                        }, "Inizia partita" }
                        if error() { p { role: "alert", "Non è stato possibile avviare la partita." } }
                    }
                }
                figure { class: "classic-map",
                    div { class: "map-panel",
                        svg { id: "historical-map", class: "atlas-map quiz-map", role: if awaiting.is_some() { "group" } else { "img" },
                            "aria-label": if demo { "Mappa delle subregioni dimostrative" } else { "Mappa delle subregioni" }, view_box: "{view_box}",
                            if demo {
                                g { "aria-hidden": "true",
                                    for item in crate::atlas().municipalities() {
                                        path { key: "{item.id.0}", class: "municipality inactive", d: item.geometry.svg_path.as_str(),
                                            fill_rule: "evenodd", vector_effect: "non-scaling-stroke" }
                                    }
                                }
                            }
                            for (region, geometry) in choices {
                                {
                                    let id = region.id;
                                    let correct = result.is_some_and(|answer| answer.correct && answer.selected == id);
                                    let wrong = result.is_some_and(|answer| !answer.correct && answer.selected == id);
                                    let revealed = result.is_some_and(|answer| !answer.correct)
                                        && question.is_some_and(|question| question.region == id);
                                    let class = choice_class(true, false, correct, wrong, revealed);
                                    rsx! {
                                        path { key: "{id.0}", id: "region-{id.0}", class,
                                            d: geometry.svg_path.as_str(), fill_rule: "evenodd", vector_effect: "non-scaling-stroke",
                                            role: awaiting.map(|_| "button"),
                                            tabindex: awaiting.map(|_| "0"),
                                            "aria-label": awaiting.map(|_| "Seleziona territorio"),
                                            onclick: move |_| if let Some(question) = awaiting { let _ = session.write().submit(question, id); },
                                            onkeydown: move |event| {
                                                if let Some(question) = awaiting && presses_map_option(event) { let _ = session.write().submit(question, id); }
                                            },
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if demo && question.is_some() { MapViewButton { whole_island, local_label: "Inquadra le subregioni" } }
                    if !demo { HistoricalNote {} }
                    AtlasCredit {}
                }
            }
        }
    }
}
