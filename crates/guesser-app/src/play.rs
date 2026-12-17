use crate::{sardinia_map::*, *};
use guesser_core::{geography::MunicipalityId, historical::HistoricalRegionId, play::Prompt};

fn advance(mut p: Player, prompt: Prompt) {
    {
        let mut lock = p.run.write();
        let run = lock.as_mut().unwrap();
        if run.advance(prompt).is_err() {
            return;
        }
        if run.prompt().is_some() {
            document::eval(
                "requestAnimationFrame(() => document.getElementById('target')?.focus({preventScroll:true}))",
            );
            return;
        }
    }
    let clock = document::eval("return player.finish()");
    spawn(async move {
        let (millis, date) = clock.join::<(u64, String)>().await.unwrap_or_default();
        let game = {
            let mut lock = p.run.write();
            let run = lock.as_mut().unwrap();
            run.game.millis = millis;
            run.game.date = date;
            run.game.clone()
        };
        let record = p.profile.write().add(game);
        p.save();
        document::eval(if record {
            "player.sound('record')"
        } else {
            "player.sound('done')"
        });
        p.go(Page::End(record));
    });
}

#[component]
pub fn Play() -> Element {
    let mut p = use_context::<Player>();
    let mut whole = use_signal(|| false);
    let lock = p.run.read();
    let run = lock.as_ref().unwrap();
    let Some(q) = run.prompt() else {
        return rsx! {
            main { "Risultati…" }
        };
    };
    let mode = run.game.key.scope.mode;
    let score = run.game.score();
    let number = (score.evaluated + usize::from(q.result.is_none() && !q.retry)).min(run.total);
    let municipality = |id| {
        p.maps
            .atlas
            .municipality(MunicipalityId(id))
            .unwrap()
            .name
            .as_str()
    };
    let origin = q.target.origin.map(municipality);
    let regions = mode == Mode::Subregions;
    let name = if regions {
        p.maps
            .history
            .region(HistoricalRegionId(q.target.id))
            .unwrap()
            .name
            .as_str()
    } else {
        municipality(q.target.id)
    };
    let missed = q.result.is_some_and(|a| !a.1);
    let retry = missed && origin.is_some();
    let last = number == run.total && !retry;
    let choose = EventHandler::new(move |id: u32| {
        if let Ok(hit) = p.run.write().as_mut().unwrap().submit(q, id) {
            document::eval(if hit {
                "player.sound('hit')"
            } else {
                "player.sound('miss')"
            });
        }
    });
    let (active, mut found) = run.choices();
    if let Some((id, true)) = q.result {
        found.insert(MunicipalityId(id));
    }
    let interaction = MapInteraction {
        active,
        found,
        origin: q.target.origin.map(MunicipalityId),
        wrong: q.result.filter(|a| !a.1).map(|a| MunicipalityId(a.0)),
        revealed: missed.then_some(MunicipalityId(q.target.id)),
        whole_island: whole(),
        on_select: q
            .result
            .is_none()
            .then(|| EventHandler::new(move |id: MunicipalityId| choose.call(id.0))),
    };
    let map_key = format!("{:?}-{}", q.target.origin, whole());
    rsx! {
        main { class: "game",
            Bar { label: title(mode), playing: true,
                span { class: "counter",
                    if run.game.review {
                        "Ripasso · "
                    }
                    "{number} / {run.total}"
                }
            }
            div { class: "track",
                div { style: "width:{100.0*number as f64/run.total as f64}%" }
            }
            section { class: "prompt", aria_live: "polite",
                small {
                    if let Some(origin) = origin {
                        "Da {origin}"
                    } else if regions {
                        "Trova la subregione"
                    } else {
                        "Trova il comune"
                    }
                }
                h1 { id: "target", tabindex: "-1", "{name}" }
                div { class: "score",
                    span { "{score.points()} punti" }
                    span { class: if score.streak > 1 { "hot" } else { "" }, "Serie {score.streak}" }
                }
            }
            div { class: "map", key: "{map_key}",
                if regions {
                    RegionMap { q, choose }
                } else {
                    SardiniaMap { dataset: p.maps.atlas, interaction }
                }
            }
            div { class: "camera",
                button {
                    aria_label: "Riduci",
                    onclick: move |_| {
                        document::eval("player.step(0.7)");
                    },
                    Icon { name: "minus" }
                }
                button {
                    aria_label: "Ingrandisci",
                    onclick: move |_| {
                        document::eval("player.step(1.43)");
                    },
                    Icon { name: "plus" }
                }
                button {
                    aria_label: "Ripristina inquadratura",
                    onclick: move |_| {
                        document::eval("player.reset()");
                    },
                    Icon { name: "reset" }
                }
                if !regions {
                    button { id: "frame", onclick: move |_| whole.toggle(),
                        if whole() {
                            "Area di gioco"
                        } else {
                            "Tutta l’isola"
                        }
                    }
                }
            }
            div { class: "feedback", role: "status",
                if let Some((_, hit)) = q.result {
                    strong {
                        class: if hit { "success" } else { "error" },
                        id: "answer-feedback",
                        if hit {
                            if q.retry {
                                "Trovato · 0 pt"
                            } else {
                                "Corretto! +100"
                            }
                        } else {
                            "Errore · 0 pt"
                            small { "Soluzione tratteggiata" }
                        }
                    }
                    button {
                        class: if last { "primary finish" } else { "primary" },
                        id: "next-question",
                        onmounted: move |event| async move {
                            let _ = event.data().set_focus(true).await;
                        },
                        onkeydown: stop_repeated_activation,
                        onclick: move |_| advance(p, q),
                        if retry {
                            "Riprova"
                        } else if last {
                            "Risultati"
                        } else {
                            "Avanti"
                        }
                        Icon { name: "next" }
                    }
                } else {
                    span {
                        if q.retry {
                            "Riprova a trovare il confinante"
                        } else {
                            "Seleziona il territorio sulla mappa"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn RegionMap(q: Prompt, choose: EventHandler<u32>) -> Element {
    let data = use_context::<Player>().maps.history;
    let frame = svg_bounds(padded(data.render_bounds));
    let enabled = q.result.is_none().then_some("button");
    rsx! {
        svg {
            id: "historical-map",
            class: "quiz-map",
            role: "group",
            "aria-label": "Subregioni della Sardegna",
            view_box: frame,
            g {
                for region in data.approved_regions() {
                    if let Some(shape) = data.geometry(region.id) {
                        {
                            let id = region.id.0;
                            let class = choice_class(
                                true,
                                false,
                                q.result == Some((id, true)),
                                q.result == Some((id, false)),
                                q.result.is_some() && q.target.id == id,
                            );
                            rsx! {
                                path {
                                    key: "{id}",
                                    id: "region-{id}",
                                    class,
                                    d: shape.svg_path.as_str(),
                                    fill_rule: "evenodd",
                                    vector_effect: "non-scaling-stroke",
                                    role: enabled,
                                    tabindex: enabled.map(|_| "0"),
                                    "aria-label": enabled.map(|_| "Seleziona territorio"),
                                    onclick: move |_| {
                                        if enabled.is_some() {
                                            choose.call(id)
                                        }
                                    },
                                    onkeydown: move |e| {
                                        if enabled.is_some() && presses_map_option(e) {
                                            choose.call(id)
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
