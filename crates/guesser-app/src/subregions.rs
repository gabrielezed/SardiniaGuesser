use dioxus::prelude::*;
use guesser_core::subregions::{RegionPhase, SubregionsSession};

use crate::{
    classic::{random_seed, suppress_repeated_enter},
    sardinia_map::{centered_frame, padded, svg_bounds},
};

#[component]
pub fn SubregionsGame(geography: crate::modes::HistoricalSource, seed: Option<u64>) -> Element {
    let geography = geography.0;
    let dataset = crate::atlas();
    let mut session = use_signal(|| SubregionsSession::new(geography));
    let mut answer = use_signal(String::new);
    let mut centered = use_signal(|| false);
    let mut error = use_signal(|| false);
    let (question, result, summary) = match session.read().phase() {
        RegionPhase::Configuration => (None, None, None),
        RegionPhase::AwaitingAnswer(question) => (Some(question), None, None),
        RegionPhase::Evaluated(question, result) => (Some(question), Some(result), None),
        RegionPhase::Completed(summary) => (None, None, Some(summary)),
    };
    let target = question.map(|question| question.region);
    let region_bounds = geography.render_bounds;
    let frame = target
        .filter(|_| centered())
        .and_then(|id| geography.geometry(id))
        .map_or_else(
            || padded(region_bounds),
            |geometry| centered_frame(region_bounds, geometry.render_bounds, 3.2),
        );
    let view_box = svg_bounds(frame);
    rsx! {
        main { class: "classic",
            header { class: "classic-header", h1 { "SardiniaGuesser" } p { "Modalità Subregioni" } }
            div { class: if question.is_some() { "classic-layout playing" } else { "classic-layout" },
                section { class: "classic-panel",
                    if let Some(question) = question {
                        p { "Subregione {question.number} di {question.total}" }
                        h2 { "Qual è questa subregione?" }
                        form {
                            onsubmit: move |event| {
                                event.prevent_default();
                                let _ = session.write().submit(question, &answer.read());
                            },
                            onkeydown: suppress_repeated_enter,
                            label { r#for: "region-answer", "Nome della subregione" }
                            input {
                                id: "region-answer", r#type: "text", value: "{answer}",
                                autocomplete: "off", "autocorrect": "off", autocapitalize: "none", spellcheck: "false",
                                readonly: result.is_some(),
                                oninput: move |event| answer.set(event.value()),
                                onmounted: move |event| async move { let _ = event.data().set_focus(true).await; },
                            }
                            if result.is_none() {
                                button { r#type: "submit", disabled: answer.read().trim().is_empty(), "Conferma" }
                            }
                        }
                        if let Some(result) = result {
                            p { id: "region-feedback", class: "answer-feedback", role: "status",
                                if result.correct { "Risposta corretta!" } else { "La subregione è {result.official_name}." }
                            }
                            button { id: "region-next", onmounted: move |event| async move { let _ = event.data().set_focus(true).await; }, onclick: move |_| {
                                if session.write().advance(question).is_ok() { answer.set(String::new()); }
                            }, if question.number == question.total { "Concludi partita" } else { "Prossima subregione" } }
                        }
                    } else {
                        if let Some(summary) = summary {
                            h2 { "Partita conclusa" }
                            p { "{summary.correct} risposte corrette su {summary.evaluated}." }
                        } else {
                            h2 { "Riconosci le subregioni" }
                        }
                        button { id: "region-start", onclick: move |_| {
                            error.set(seed.or_else(random_seed).is_none_or(|seed| session.write().start(seed).is_err()));
                            centered.set(false);
                        }, "Inizia partita" }
                        if error() { p { role: "alert", "Non è stato possibile avviare la partita." } }
                    }
                }
                figure { class: "classic-map",
                    div { class: "map-panel subregion-map",
                        svg { id: "historical-map", class: "atlas-map", role: "img", "aria-label": "Subregioni della Sardegna", view_box: "{view_box}",
                            g { class: "subregion-context", "aria-hidden": "true",
                                for item in dataset.municipalities() {
                                    path { key: "{item.id.0}", class: "municipality", d: item.geometry.svg_path.as_str(),
                                        fill_rule: "evenodd", vector_effect: "non-scaling-stroke" }
                                }
                            }
                            for region in geography.approved_regions().filter(|region| Some(region.id) != target)
                                .chain(target.and_then(|id| geography.region(id))) {
                                if let Some(geometry) = geography.geometry(region.id) {
                                    path { key: "{region.id.0}", id: "region-{region.id.0}",
                                        class: if Some(region.id) == target { "municipality selected" } else { "municipality historical-outline" },
                                        d: geometry.svg_path.as_str(), fill_rule: "evenodd", vector_effect: "non-scaling-stroke" }
                                }
                            }
                        }
                    }
                    if target.is_some() {
                        button { id: "region-center", class: "secondary map-zoom", onclick: move |_| centered.toggle(),
                            if centered() { "Tutta la Sardegna" } else { "Centra la subregione" }
                        }
                    }
                    crate::classic::AtlasCredit {}
                }
            }
        }
    }
}
