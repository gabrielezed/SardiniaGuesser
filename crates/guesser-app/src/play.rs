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
        let next = Learning::derive(p.maps, &p.profile.peek());
        let earned = next
            .goals
            .iter()
            .filter_map(|(id, g)| {
                (g.unlocked.is_some()
                    && p.learning
                        .peek()
                        .goals
                        .get(id)
                        .is_none_or(|old| old.unlocked.is_none()))
                .then_some(*id)
            })
            .collect();
        p.earned.set(earned);
        p.learning.set(next);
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
            main { {tr().results_wait} }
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
            dialog { id: "leave", aria_labelledby: "leave-title",
                h2 { id: "leave-title", {tr().leave_title} }
                p { {tr().leave_body} }
                button { id: "continue", onclick: |_| { document::eval("player.cancelLeave()"); }, {tr().keep_playing} }
                button { id: "abandon", onclick: move |_| p.abandon(), {tr().abandon} }
            }
            Bar { label: title(mode),
                span { class: "counter",
                    if run.game.review {
                        {tr().review_prefix}
                    }
                    "{num(number)} / {num(run.total)}"
                }
            }
            div { class: "track",
                div { style: "width:{100.0*number as f64/run.total as f64}%" }
            }
            section { class: "prompt", aria_live: "polite",
                small {
                    if let Some(origin) = origin {
                        {param(tr().from, origin)}
                    } else if regions {
                        {tr().find_region}
                    } else {
                        {tr().find_town}
                    }
                }
                h1 { id: "target", tabindex: "-1", "{name}" }
                div { class: "score",
                    span { {param(tr().points, num(score.points()))} }
                    span { class: if score.streak > 1 { "hot" } else { "" },
                        {param(tr().streak, num(score.streak))}
                    }
                }
            }
            div { class: "map", key: "{map_key}", "data-frame": "{map_key}",
                if regions {
                    RegionMap { q, choose }
                } else {
                    SardiniaMap { dataset: p.maps.atlas, interaction }
                }
            }
            div { class: "camera",
                Camera {}
                if !regions {
                    button { id: "frame", onclick: move |_| whole.toggle(),
                        if whole() {
                            {tr().play_area}
                        } else {
                            {tr().island}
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
                                {tr().found}
                            } else {
                                {tr().correct}
                            }
                        } else {
                            {tr().wrong}
                            small { {tr().solution} }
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
                            {tr().retry}
                        } else if last {
                            {tr().results}
                        } else {
                            {tr().next}
                        }
                        Icon { name: "next" }
                    }
                } else {
                    span {
                        if q.retry {
                            {tr().retry_hint}
                        } else {
                            {tr().select_hint}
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
            "aria-label": tr().region_map,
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
                                    "aria-label": enabled.map(|_| tr().select),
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

#[component]
pub fn Camera() -> Element {
    rsx! {
        button {
            aria_label: tr().out,
            onclick: move |_| {
                document::eval("player.step(0.7)");
            },
            Icon { name: "minus" }
        }
        button {
            aria_label: tr().zoom_in,
            onclick: move |_| {
                document::eval("player.step(1.43)");
            },
            Icon { name: "plus" }
        }
        button {
            aria_label: tr().reset_frame,
            onclick: move |_| {
                document::eval("player.reset()");
            },
            Icon { name: "reset" }
        }
    }
}
