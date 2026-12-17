use crate::*;
pub const MODES: [Mode; 4] = [
    Mode::Classic,
    Mode::Historical,
    Mode::Subregions,
    Mode::Borders,
];
pub fn title(mode: Mode) -> &'static str {
    match mode {
        Mode::Classic => "Classica",
        Mode::Historical => "Storica",
        Mode::Subregions => "Subregioni",
        Mode::Borders => "Confini",
    }
}

#[component]
pub fn Icon(name: &'static str) -> Element {
    let d = match name {
        "Classica" => {
            "M12 22S4 14 4 9a8 8 0 1 1 16 0c0 5-8 13-8 13ZM15 9a3 3 0 1 1-6 0 3 3 0 1 1 6 0"
        }
        "Storica" => "M3 5v5h5M3 10a9 9 0 1 1 1 7M12 7v5l4 2",
        "Subregioni" => "M2 5l7-3 6 3 7-3v17l-7 3-6-3-7 3zM9 2v17M15 5v17",
        "Confini" => "M9 4H3v16h6M15 4h6v16h-6M13 2l-3 6 4 6-3 8",
        "records" => "M3 21h18M5 17v-6h3v6zM11 17V3h3v14zM17 17V7h3v10z",
        "settings" => {
            "M3 6h4m4 0h10M3 18h10m4 0h4M11 6a2 2 0 1 1-4 0 2 2 0 1 1 4 0M17 18a2 2 0 1 1-4 0 2 2 0 1 1 4 0"
        }
        "back" => "M20 12H4m7-7-7 7 7 7",
        "reset" => "M3 9V3h6m6 0h6v6m0 6v6h-6m-6 0H3v-6M9 12h6m-3-3v6",
        "plus" => "M4 12h16M12 4v16",
        "minus" => "M4 12h16",
        "check" => "M4 12l5 5L20 6",
        _ => "M9 5l7 7-7 7",
    };
    rsx! {
        svg {
            class: "icon",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.8",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            path { d }
        }
    }
}

#[component]
pub fn Home() -> Element {
    let mut p = use_context::<Player>();
    let frame = sardinia_map::svg_bounds(p.maps.history.render_bounds);
    rsx! {
        main { class: "home",
            header {
                div {
                    small { "ATLANTE INTERATTIVO" }
                    h1 {
                        "Sardinia"
                        span { "Guesser" }
                    }
                }
                svg { class: "island", view_box: frame, "aria-hidden": "true",
                    for shape in &p.maps.history.geometries {
                        path {
                            d: shape.geometry.svg_path.as_str(),
                            fill_rule: "evenodd",
                            vector_effect: "non-scaling-stroke",
                        }
                    }
                }
            }
            h2 { "Scegli una modalità" }
            div { class: "mode-list",
                for (mode, id, description) in [
                    (Mode::Classic, "classic", "Trova i comuni per provincia"),
                    (Mode::Historical, "historical", "Trova i comuni per area storica"),
                    (Mode::Subregions, "subregions", "Riconosci le 42 aree storiche"),
                    (Mode::Borders, "borders", "Individua i comuni confinanti"),
                ]
                {
                    button {
                        id: "mode-{id}",
                        onclick: move |_| {
                            p.scope.set(Scope::new(mode));
                            p.go(Page::Setup)
                        },
                        span { class: "badge",
                            Icon { name: title(mode) }
                        }
                        div {
                            strong { "{title(mode)}" }
                            span { "{description}" }
                        }
                        Icon { name: "next" }
                    }
                }
            }
            nav {
                button { id: "records", onclick: move |_| p.go(Page::Records),
                    Icon { name: "records" }
                    "I miei record"
                }
                button { id: "settings", onclick: move |_| p.go(Page::Preferences),
                    Icon { name: "settings" }
                    "Impostazioni"
                }
            }
        }
    }
}

#[component]
pub fn Bar(
    label: &'static str,
    #[props(default = false)] playing: bool,
    children: Element,
) -> Element {
    let p = use_context::<Player>();
    rsx! {
        header { class: "bar",
            button {
                class: "back",
                aria_label: "Indietro",
                onclick: move |_| p.go(if playing { Page::Setup } else { Page::Home }),
                Icon { name: "back" }
            }
            strong { "{label}" }
            {children}
        }
    }
}
pub fn areas(historical: bool, maps: Maps<'static>) -> Vec<(u32, &'static str)> {
    let mut list: Vec<_> = if historical {
        maps.history
            .membership_groups()
            .map(|r| (r.id.0, r.name.as_str()))
            .collect()
    } else {
        maps.atlas
            .groups()
            .iter()
            .map(|g| (g.id.0, g.name.as_str()))
            .collect()
    };
    list.sort_by_key(|a| a.1);
    list
}
pub fn area_name(scope: &Scope) -> String {
    if scope.mode == Mode::Subregions {
        return "Sardegna".into();
    }
    let list = areas(scope.historical, maps());
    let mut names: Vec<_> = list
        .iter()
        .filter(|a| scope.areas.contains(&a.0))
        .map(|a| a.1)
        .collect();
    if names.len() == list.len() {
        names = vec!["Sardegna"];
    }
    let prefix = if scope.mode != Mode::Borders {
        ""
    } else if scope.historical {
        "Storiche · "
    } else {
        "Province · "
    };
    format!("{prefix}{}", names.join(", "))
}

#[component]
pub fn Setup() -> Element {
    let mut p = use_context::<Player>();
    let scope = (p.scope)();
    let mode = scope.mode;
    let regions = mode == Mode::Subregions;
    let list = areas(scope.historical, p.maps);
    let ids: std::collections::BTreeSet<_> = list.iter().map(|a| a.0).collect();
    let all = scope.areas == ids;
    let count = if regions {
        list.len()
    } else {
        p.maps.pool(&scope).unwrap_or_default().len()
    };
    rsx! {
        main { class: "setup",
            Bar { label: title(mode),
                span {}
            }
            h1 {
                match mode {
                    Mode::Borders => "Da dove partiamo?",
                    Mode::Subregions => "Trova le subregioni",
                    Mode::Historical => "Scegli le aree storiche",
                    _ => "Province e città metropolitane",
                }
            }
            if mode == Mode::Borders {
                p {
                    "Scegli le origini. I confinanti possono trovarsi anche fuori dalle aree selezionate."
                }
                nav {
                    for (historical, name) in [(false, "Province"), (true, "Subregioni")] {
                        button {
                            aria_pressed: "{scope.historical==historical}",
                            onclick: move |_| {
                                if p.scope.peek().historical != historical {
                                    let mut s = p.scope.write();
                                    s.historical = historical;
                                    s.areas.clear();
                                }
                            },
                            "{name}"
                        }
                    }
                }
            }
            if scope.historical {
                p { class: "historical-note",
                    "Le aree storiche sono indicative e raggruppano i comuni attuali."
                }
            }
            if regions {
                p { "Leggi il nome e tocca l’area sulla mappa. Una domanda per ogni subregione." }
            } else {
                label { class: "area",
                    input {
                        id: "all-areas",
                        r#type: "checkbox",
                        checked: all,
                        onchange: move |_| p.scope.write().areas = if all { Default::default() } else { ids.clone() },
                    }
                    "Tutta la Sardegna"
                }
                div { class: "areas",
                    for (id, name) in list {
                        label { key: "{scope.historical}-{id}", class: "area",
                            input {
                                id: "area-{id}",
                                r#type: "checkbox",
                                checked: scope.areas.contains(&id),
                                onchange: move |e| {
                                    let mut s = p.scope.write();
                                    if e.checked() {
                                        s.areas.insert(id);
                                    } else {
                                        s.areas.remove(&id);
                                    }
                                },
                            }
                            "{name}"
                        }
                    }
                }
            }
            footer {
                strong {
                    "{count} "
                    if regions {
                        "subregioni"
                    } else if mode == Mode::Borders {
                        "origini"
                    } else {
                        "comuni"
                    }
                }
                button {
                    id: "start-game",
                    class: "primary",
                    disabled: count == 0,
                    onclick: move |_| p.start(false),
                    "Inizia partita"
                    Icon { name: "next" }
                }
            }
        }
    }
}
