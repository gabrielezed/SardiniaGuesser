use crate::*;
use Goal::*;

fn describe(goal: Goal) -> (String, &'static str, &'static str) {
    let t = tr();
    match goal {
        Towns(n) => (param(t.town_goal, num(n)), t.recognize, "classic"),
        Regions(n) => (param(t.region_goal, num(n)), t.recognize, "subregions"),
        Pairs(n) => (param(t.pairs, num(n)), t.pairs_desc, "borders"),
        Streak(n) => (param(t.chain, n), t.chain_desc, "records"),
        Completed => (t.first_game.into(), t.first_desc, "classic"),
        Perfect => (t.perfect.into(), t.perfect_desc, "check"),
        Area {
            historical,
            id,
            master,
        } => {
            let name = areas(historical, maps())
                .into_iter()
                .find(|a| a.0 == id)
                .unwrap()
                .1;
            let (label, hint) = if master {
                (t.mastered, t.area_solid)
            } else {
                (t.recognized, t.area_known)
            };
            (
                format!("{name} · {label}"),
                hint,
                if historical { "subregions" } else { "classic" },
            )
        }
    }
}

#[component]
pub fn Announcement() -> Element {
    let p = use_context::<Player>();
    let earned = p.earned.read();
    let Some(first) = earned.first() else {
        return rsx! {};
    };
    let title = if earned.len() == 1 {
        format!("{} · {}", tr().unlock, describe(*first).0)
    } else {
        format!("{} · {}", tr().unlocks, earned.len())
    };
    rsx! {
        div { role: "status", class: "notice",
            Icon { name: "check" }
            "{title}"
        }
    }
}

#[component]
pub fn Meter(value: usize, total: usize) -> Element {
    let width = 100. * value as f64 / total.max(1) as f64;
    rsx! {
        div { class: "track",
            div { style: "width:{width}%" }
        }
    }
}

#[component]
pub fn Goals() -> Element {
    let p = use_context::<Player>();
    let learning = p.learning.read();
    let t = tr();
    let mut category = use_signal(|| 0);
    let mut selected = use_signal(|| None::<u32>);
    let categories = [t.explore, t.games, t.borders, t.provinces, t.history];
    let group = |goal: &Goal| match goal {
        Towns(_) | Regions(_) => 0,
        Completed | Perfect | Streak(_) => 1,
        Pairs(_) => 2,
        Area {
            historical: false, ..
        } => 3,
        Area { .. } => 4,
    };
    rsx! {
        main { class: "records goals",
            Bar { label: t.goals,
                span { class: "counter", "{learning.earned()} / {learning.goals.len()}" }
            }
            nav { class: "categories",
                for (i, label) in categories.into_iter().enumerate() {
                    button {
                        aria_pressed: "{category()==i}",
                        onclick: move |_| {
                            category.set(i);
                            selected.set(None);
                        },
                        "{label}"
                    }
                }
            }
            if category() >= 3 {
                select {
                    id: "goal-area",
                    aria_label: t.areas,
                    value: selected().map(|n| n.to_string()).unwrap_or_default(),
                    onchange: move |e| selected.set(e.value().parse().ok()),
                    option { value: "", {t.all_areas} }
                    for (id, name) in areas(category() == 4, p.maps) {
                        option { value: "{id}", "{name}" }
                    }
                }
            }
            for (&id, state) in learning
                .goals
                .iter()
                .filter(|(goal, _)| {
                    group(goal) == category()
                        && !matches!(
                            goal,
                            Area { id, .. }
                            if selected().is_some_and(|s| s != *id)
                        )
                })
            {
                {
                    let (name, description, icon) = describe(id);
                    let done = state.unlocked.is_some();
                    let value = if done { state.total } else { state.current };
                    rsx! {
                        article { class: if done { "goal earned" } else { "goal" },
                            span { class: "badge",
                                Icon { name: icon }
                            }
                            div {
                                strong { "{name}" }
                                p { "{description}" }
                                small {
                                    if done {
                                        {t.complete}
                                        if let Some(raw) = state.unlocked.as_ref().filter(|s| !s.is_empty()) {
                                            " · {date(raw)}"
                                        }
                                    } else {
                                        {t.partial}
                                    }
                                    " · {num(value)} / {num(state.total)}"
                                }
                                Meter { value, total: state.total }
                            }
                        }
                    }
                }
            }
        }
    }
}
