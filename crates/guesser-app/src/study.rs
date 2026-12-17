use crate::*;
use guesser_core::{geography::MunicipalityId, historical::HistoricalRegionId};
use sardinia_map::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Layer {
    Town,
    Province,
    Region,
    Members,
}
use Layer::*;
const LAYERS: [Layer; 4] = [Town, Province, Region, Members];
impl Layer {
    fn title(self, mastery: bool) -> &'static str {
        let t = tr();
        match self {
            Town => t.towns,
            Province if mastery => t.by_province,
            Province => t.administrative,
            Region if mastery => t.target_regions,
            Region => t.history,
            Members => t.aggregate,
        }
    }
    fn aggregate(self) -> bool {
        matches!(self, Province | Members)
    }
    fn list(self) -> Vec<(u32, &'static str)> {
        if self == Town {
            atlas()
                .municipalities()
                .iter()
                .map(|m| (m.id.0, m.name.as_str()))
                .collect()
        } else {
            areas(self != Province, maps())
        }
    }
    fn path(self, id: u32) -> &'static str {
        match self {
            Town => &atlas().geometry(MunicipalityId(id)).unwrap().svg_path,
            Province => province::path(id),
            _ => {
                &maps()
                    .history
                    .geometry(HistoricalRegionId(id))
                    .unwrap()
                    .svg_path
            }
        }
    }
    fn practice(self, id: u32, l: &Learning) -> Practice {
        if self == Town {
            l.towns[&id]
        } else {
            l.regions[&id]
        }
    }
    fn level(self, id: u32, l: &Learning) -> Level {
        if self.aggregate() {
            l.areas[&(self == Members, id)].level()
        } else {
            self.practice(id, l).level()
        }
    }
    fn scope(self, id: Option<u32>) -> Scope {
        let mut scope = Scope::new(match self {
            Town | Province => Mode::Classic,
            Members => Mode::Historical,
            Region => Mode::Subregions,
        });
        if self.aggregate()
            && let Some(id) = id
        {
            scope.areas.insert(id);
        } else if self != Region {
            scope
                .areas
                .extend(areas(scope.historical, maps()).iter().map(|a| a.0));
        }
        scope
    }
}
fn level_name(level: Level, aggregate: bool) -> &'static str {
    let t = tr();
    match level {
        Level::Unseen => t.unseen,
        Level::Review if aggregate => t.partial,
        Level::Review => t.due,
        Level::Recognized if aggregate => t.area_full,
        Level::Recognized => t.known,
        Level::Mastered => t.solid,
    }
}
fn fold(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .filter_map(|c| {
            Some(match c {
                'à' | 'á' => 'a',
                'è' | 'é' => 'e',
                'ì' | 'í' => 'i',
                'ò' | 'ó' => 'o',
                'ù' | 'ú' => 'u',
                '’' => '\'',
                '\u{300}'..='\u{36f}' => return None,
                _ => c,
            })
        })
        .collect()
}
#[test]
fn accents() {
    assert_eq!(fold("CITTÀ"), fold("citta"));
    assert_eq!(fold("Olìena"), fold("OLIENA"));
}

#[component]
pub fn Explore(mastery: bool) -> Element {
    let mut p = use_context::<Player>();
    let mut layer = use_signal(|| Town);
    let mut selected = use_signal(|| None::<u32>);
    let mut labels = use_signal(|| !mastery);
    let mut query = use_signal(String::new);
    let t = tr();
    let active = layer();
    let layers = &LAYERS[..if mastery { 4 } else { 3 }];
    let lookup = fold(query().trim());
    let mut results = vec![];
    if !lookup.is_empty() {
        for &kind in layers {
            for (id, name) in kind.list() {
                let key = fold(name);
                if key.contains(&lookup) {
                    results.push((!key.starts_with(&lookup), name, kind, id))
                }
            }
        }
        results.sort_by_key(|r| (r.0, r.1));
    }
    let focus = EventHandler::new(move |(kind, id): (Layer, u32)| {
        query.set(String::new());
        layer.set(kind);
        selected.set(Some(id));
        document::eval(&format!("requestAnimationFrame(()=>player.focus({id}))"));
    });
    let scope = active.scope(selected());
    let errors = if mastery {
        p.learning.read().review(p.maps, &scope)
    } else {
        Default::default()
    };
    rsx! {
        main { class: "explore",
            Bar { label: if mastery { t.my_island } else { t.study },
                select {
                    id: "layer",
                    "aria-label": t.layer,
                    value: "{active as usize}",
                    onchange: move |e| {
                        if let Ok(i) = e.value().parse::<usize>() {
                            layer.set(LAYERS[i]);
                            selected.set(None);
                            query.set(String::new());
                            document::eval("requestAnimationFrame(()=>player.reset())");
                        }
                    },
                    for &kind in layers {
                        option { value: "{kind as usize}", "{kind.title(mastery)}" }
                    }
                }
            }
            div { class: "lookup",
                input {
                    id: "search",
                    r#type: "search",
                    placeholder: t.search,
                    "aria-label": t.search,
                    value: query(),
                    oninput: move |e| query.set(e.value()),
                }
                if !lookup.is_empty() {
                    div { class: "matches",
                        if results.is_empty() {
                            p { {t.no_results} }
                        }
                        for (_, name, kind, id) in results {
                            button { onclick: move |_| focus.call((kind, id)),
                                "{name}"
                                small { "{kind.title(mastery)}" }
                            }
                        }
                    }
                }
            }
            StudyMap {
                active,
                mastery,
                selected,
                labels,
            }
            div { class: "camera",
                play::Camera {}
                button {
                    id: "labels",
                    "aria-pressed": "{labels()}",
                    onclick: move |_| labels.toggle(),
                    {t.labels}
                }
            }
            aside { key: "{active:?}-{selected():?}", aria_live: "polite",
                if mastery {
                    div { class: "legend",
                        for level in [Level::Unseen, Level::Review, Level::Recognized, Level::Mastered] {
                            span {
                                i { class: "{level:?}" }
                                "{level_name(level,active.aggregate())}"
                            }
                        }
                    }
                    if !errors.is_empty() {
                        button {
                            id: "practice",
                            class: "primary",
                            onclick: move |_| {
                                p.scope.set(scope.clone());
                                p.launch(Some(errors.clone()));
                            },
                            "{t.practice} ({errors.len()})"
                        }
                    }
                }
                if let Some(id) = selected() {
                    Card {
                        active,
                        id,
                        focus,
                        mastery,
                    }
                } else {
                    p { {t.inspect} }
                    if mastery {
                        small { {t.criteria} }
                    } else {
                        small { {t.approx} }
                    }
                }
            }
        }
    }
}

#[component]
fn StudyMap(
    active: Layer,
    mastery: bool,
    mut selected: Signal<Option<u32>>,
    labels: Signal<bool>,
) -> Element {
    let p = use_context::<Player>();
    let learning = p.learning.read();
    let frame = svg_bounds(padded(atlas().render_bounds));
    let mut list = active.list();
    list.sort_by_key(|a| Some(a.0) == selected());
    rsx! {
        div { class: "map",
            svg {
                id: "study-map",
                class: "quiz-map",
                role: "group",
                "aria-label": active.title(mastery),
                view_box: frame,
                "data-labels": "{labels()}",
                "data-layer": "{active:?}",
                onmounted: move |_| {
                    document::eval("player.reset()");
                },
                g {
                    for (id, name) in list {
                        {
                            let level = active.level(id, &learning);
                            let state = if mastery { format!("{level:?}") } else { String::new() };
                            let label = if mastery {
                                format!("{name} · {}", level_name(level, active.aggregate()))
                            } else {
                                name.into()
                            };
                            rsx! {
                                path {
                                    key: "{active:?}-{id}",
                                    id: "place-{id}",
                                    class: "municipality {state}",
                                    "data-name": name,
                                    d: active.path(id),
                                    fill_rule: "evenodd",
                                    vector_effect: "non-scaling-stroke",
                                    role: "button",
                                    "aria-label": label,
                                    "aria-pressed": "{Some(id)==selected()}",
                                    tabindex: "0",
                                    onclick: move |_| selected.set(Some(id)),
                                    onkeydown: move |e| {
                                        if presses_map_option(e) {
                                            selected.set(Some(id))
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
                g { class: "map-names", "aria-hidden": "true" }
            }
        }
    }
}

#[component]
fn Card(mastery: bool, active: Layer, id: u32, focus: EventHandler<(Layer, u32)>) -> Element {
    let mut p = use_context::<Player>();
    let l = p.learning.read();
    let t = tr();
    let name = active.list().into_iter().find(|a| a.0 == id).unwrap().1;
    let town = active == Town;
    let historical = active != Province;
    let scope = if historical { Members } else { Province }.scope(Some(id));
    let mut borders = scope.clone();
    borders.mode = Mode::Borders;
    let mut members = if town {
        atlas()
            .adjacency
            .as_ref()
            .unwrap()
            .index()
            .remove(&MunicipalityId(id))
            .unwrap_or_default()
            .into_iter()
            .collect::<Vec<_>>()
    } else {
        p.maps.pool(&scope).unwrap()
    };
    let lookup = |id| atlas().municipality(id).unwrap().name.as_str();
    members.sort_by_key(|&m| lookup(m));
    rsx! {
        section { class: "card",
            h1 { "{name}" }
            if town {
                {
                    let group = atlas()
                        .municipality(MunicipalityId(id))
                        .unwrap()
                        .administrative_group;
                    let region = p
                        .maps
                        .history
                        .memberships
                        .iter()
                        .find(|m| m.municipality.0 == id)
                        .unwrap()
                        .region;
                    rsx! {
                        p { "{atlas().group(group).unwrap().name} · {p.maps.history.region(region).unwrap().name}" }
                    }
                }
            }
            if !active.aggregate() {
                {
                    let stats = active.practice(id, &l);
                    let last = match stats.last {
                        None => "—",
                        Some(true) => t.right,
                        Some(false) => t.miss,
                    };
                    rsx! {
                        strong { "{level_name(stats.level(),false)}" }
                        if mastery || stats.attempts > 0 {
                            div { class: "stats",
                                profile::Stat { label: t.attempts, value: num(stats.attempts) }
                                profile::Stat { label: t.first, value: num(stats.hits) }
                                profile::Stat {
                                    label: t.accuracy,
                                    value: if stats.attempts == 0 { "—".into() } else { percent(100. * stats.hits as f64 / stats.attempts as f64) },
                                }
                                profile::Stat { label: t.last, value: last.to_string() }
                            }
                        }
                    }
                }
            }
            if !town {
                {
                    let a = l.areas[&(historical, id)];
                    rsx! {
                        for (label, n) in [(t.coverage, a.recognized), (t.mastered, a.mastered)] {
                            small { "{label} · {n}/{a.total} · {percent(100.*n as f64/a.total as f64)}" }
                            goals::Meter { value: n, total: a.total }
                        }
                    }
                }
                nav {
                    button {
                        id: "area-play",
                        class: "primary",
                        onclick: move |_| {
                            p.scope.set(scope.clone());
                            p.go(Page::Setup)
                        },
                        {title(scope.mode)}
                    }
                    if p.maps.pool(&borders).is_ok_and(|v| !v.is_empty()) {
                        button {
                            id: "area-borders",
                            onclick: move |_| {
                                p.scope.set(borders.clone());
                                p.go(Page::Setup)
                            },
                            {t.borders}
                        }
                    }
                }
            }
            h2 {
                if town {
                    {t.neighbours}
                } else {
                    {count_label(members.len(), false, false)}
                }
            }
            div { class: "members",
                if members.is_empty() {
                    small { {t.no_neighbours} }
                }
                for m in members {
                    button { onclick: move |_| focus.call((Town, m.0)), "{lookup(m)}" }
                }
            }
        }
    }
}
