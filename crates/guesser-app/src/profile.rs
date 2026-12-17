use crate::*;
fn time(ms: u64) -> String {
    decimal(format!(
        "{}:{:02}.{:01}",
        ms / 60000,
        ms / 1000 % 60,
        ms / 100 % 10
    ))
}

#[component]
pub fn Stat(label: &'static str, value: String) -> Element {
    rsx! {
        div {
            strong { "{value}" }
            small { "{label}" }
        }
    }
}
#[component]
pub fn End(record: bool) -> Element {
    let p = use_context::<Player>();
    let lock = p.run.read();
    let game = &lock.as_ref().unwrap().game;
    let s = game.score();
    rsx! {
        main { class: "end",
            Bar { label: title(game.key.scope.mode),
                span {}
            }
            goals::Announcement {}
            section { class: "celebrate",
                span { class: "badge",
                    Icon { name: "check" }
                }
                h1 {
                    if game.review {
                        {tr().review_end}
                    } else {
                        {tr().end}
                    }
                }
                p { "{area_name(&game.key.scope)}" }
                strong { class: "points", {param(tr().points, num(s.points()))} }
                if record {
                    div { class: "record", {tr().new_best} }
                }
            }
            div { class: "stats",
                Stat { label: tr().accuracy, value: percent(s.accuracy()) }
                Stat { label: tr().time, value: time(game.millis) }
                Stat { label: tr().best, value: num(s.best) }
                Stat {
                    label: tr().first,
                    value: format!("{} / {}", num(s.correct), num(s.evaluated)),
                }
            }
            if game.key.scope.mode == Mode::Borders {
                p { {param(tr().all_found, num(s.evaluated))} }
            }
            details {
                summary { {tr().round} }
                for (target, hit) in &game.answers {
                    {
                        let town = |id| {
                            p
                                .maps
                                .atlas
                                .municipality(guesser_core::geography::MunicipalityId(id))
                                .unwrap()
                                .name
                                .as_str()
                        };
                        let name = if game.key.scope.mode == Mode::Subregions {
                            p.maps
                                .history
                                .region(guesser_core::historical::HistoricalRegionId(target.id))
                                .unwrap()
                                .name
                                .as_str()
                        } else {
                            town(target.id)
                        };
                        rsx! {
                            article {
                                if let Some(origin) = target.origin {
                                    "{town(origin)} → "
                                }
                                "{name} · "
                                if *hit {
                                    strong { class: "success", {tr().right} }
                                } else {
                                    strong { class: "error", {tr().miss} }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "actions",
                button { class: "primary", onclick: move |_| p.start(false), {tr().replay} }
                button {
                    id: "review",
                    disabled: s.correct == s.evaluated,
                    onclick: move |_| p.start(true),
                    {param(tr().review, num(s.evaluated - s.correct))}
                }
                if game.key.scope.mode != Mode::Subregions {
                    button { onclick: move |_| p.go(Page::Setup), {tr().change} }
                }
                button { onclick: move |_| p.go(Page::Home), {tr().home} }
            }
        }
    }
}

#[component]
pub fn Preferences() -> Element {
    let mut p = use_context::<Player>();
    let s = p.profile.read().settings.clone();
    let mut confirm = use_signal(|| false);
    let mut recovery = use_signal(|| false);

    rsx! {
        main {
            Bar { label: tr().settings,
                span {}
            }
            h1 { {tr().experience} }
            label { class: "area",
                {tr().language}
                select {
                    id: "language",
                    value: if english() { "en" } else { "it" },
                    onchange: move |e| {
                        p.profile.write().settings.language = Some(e.value());
                        p.save();
                    },
                    option { value: "it", "Italiano" }
                    option { value: "en", "English" }
                }
            }
            label { class: "area",
                input {
                    id: "sound",
                    r#type: "checkbox",
                    checked: s.sound,
                    onchange: move |e| {
                        p.profile.write().settings.sound = e.checked();
                        p.save();
                    },
                }
                {tr().sound}
            }
            label { class: "area",
                {tr().volume}
                " · {s.volume}%"
                input {
                    r#type: "range",
                    min: "0",
                    max: "100",
                    value: "{s.volume}",
                    disabled: !s.sound,
                    oninput: move |e| {
                        if let Ok(n) = e.value().parse() {
                            p.profile.write().settings.volume = n;
                            p.save();
                        }
                    },
                }
            }
            label { class: "area",
                input {
                    id: "motion",
                    r#type: "checkbox",
                    checked: s.motion,
                    onchange: move |e| {
                        p.profile.write().settings.motion = e.checked();
                        p.save();
                    },
                }
                {tr().motion}
            }
            nav {
                button { id: "guide", onclick: move |_| p.go(Page::Guide), {tr().guide} }
                button { id: "about", onclick: move |_| p.go(Page::About), {tr().about} }
            }
            transfer::Panel {recovery}
            h2 { {tr().data} }
            p { {tr().local} }
            if confirm() {
                strong { {tr().delete} }
                nav {
                    button { onclick: move |_| confirm.set(false), {tr().cancel} }
                    button {
                        class: "error",
                        id: "confirm",
                        onclick: move |_| {
                            recovery.set(false);
                            document::eval("player.forget()");
                            p.profile.write().games.clear();
                            p.learning.set(Learning::derive(p.maps, &p.profile.peek()));
                            p.run.set(None);
                            p.save();
                            confirm.set(false);
                        },
                        {tr().confirm}
                    }
                }
            } else {
                button {
                    id: "reset",
                    disabled: *p.blocked.read() || (p.profile.read().games.is_empty() && !recovery()),
                    onclick: move |_| confirm.set(true),
                    {tr().reset}
                }
            }
        }
    }
}

#[component]
pub fn Records() -> Element {
    let p = use_context::<Player>();
    let mut mode = use_signal(String::new);
    let mut area = use_signal(String::new);
    let profile = p.profile.read();
    let games = &profile.games;
    let version = p.maps.version();
    // The ledger cannot change while this screen is mounted. Filter cached summaries.
    let learning = p.learning.read();
    let towns = learning.towns.values().filter(|p| p.hits > 0).count();
    let regions = learning.regions.values().filter(|p| p.hits > 0).count();
    let (totals, records) = use_hook(|| {
        let mut totals = Score::default();
        for game in games {
            let s = game.score();
            totals.evaluated += s.evaluated;
            totals.correct += s.correct;
            totals.best = totals.best.max(s.best);
        }
        let records = profile
            .records()
            .into_iter()
            .map(|(k, b)| (k.clone(), b))
            .collect::<Vec<_>>();
        (totals, std::rc::Rc::new(records))
    });
    let filtered: Vec<_> = records
        .iter()
        .filter(|(k, _)| mode().is_empty() || mode() == title(k.scope.mode))
        .collect();
    let matches = |k: &RecordKey| area().is_empty() || area() == area_name(&k.scope);
    rsx! {
        main { class: "records",
            Bar { label: tr().progress,
                span {}
            }
            nav {
                button { id: "mastery", onclick: move |_| p.go(Page::Mastery),
                    Icon { name: "subregions" }
                    {tr().my_island}
                }
                button { id: "goals", onclick: move |_| p.go(Page::Goals),
                    Icon { name: "check" }
                    {tr().goals}
                }
            }
            h1 { {tr().overview} }
            div { class: "stats",
                Stat { label: tr().completed, value: num(games.len()) }
                Stat {
                    label: tr().accuracy,
                    value: if games.is_empty() { "—".to_string() } else { percent(totals.accuracy()) },
                }
                Stat { label: tr().best, value: num(totals.best) }
                Stat {
                    label: tr().towns,
                    value: format!("{} / {}", towns, p.maps.atlas.municipalities().len()),
                }
                Stat {
                    label: tr().regions,
                    value: format!("{} / {}", regions, p.maps.history.approved_regions().count()),
                }
            }
            if games.is_empty() {
                p { {tr().empty} }
            } else {
                h2 { {tr().records} }
                nav {
                    select {
                        aria_label: tr().mode,
                        onchange: move |e| {
                            mode.set(e.value());
                            area.set(String::new())
                        },
                        option { value: "", {tr().all_modes} }
                        for m in MODES {
                            option { value: title(m), "{title(m)}" }
                        }
                    }
                    select {
                        aria_label: tr().areas,
                        value: area(),
                        onchange: move |e| area.set(e.value()),
                        option { value: "", {tr().all_areas} }
                        for name in filtered
                            .iter()
                            .map(|(k, _)| area_name(&k.scope))
                            .collect::<std::collections::BTreeSet<_>>()
                        {
                            option { value: "{name}", "{name}" }
                        }
                    }
                }
                if !filtered.iter().any(|(k, _)| matches(k)) {
                    p { {tr().none} }
                }
                for (key, b) in filtered.into_iter().filter(|(k, _)| matches(k)) {
                    article {
                        strong { "{title(key.scope.mode)} · {area_name(&key.scope)}" }
                        if key.dataset != version || key.rules != 1 {
                            small {
                                {tr().atlas}
                                " {key.dataset} · "
                                {tr().rules}
                                " {key.rules}"
                            }
                        }
                        p {
                            {param(tr().points, num(b.points))}
                            " · {percent(b.accuracy)} · {time(b.time)} · "
                            {param(tr().streak, num(b.streak))}
                        }
                        small {
                            {tr().perfect_time}
                            if let Some(t) = b.perfect {
                                "{time(t)}"
                            } else {
                                "—"
                            }
                        }
                    }
                }
                h2 { {tr().recent} }
                for g in games.iter().rev().take(5) {
                    article {
                        strong {
                            if g.review {
                                {tr().review_prefix}
                            }
                            "{title(g.key.scope.mode)} · {area_name(&g.key.scope)}"
                        }
                        small {
                            "{date(&g.date)} · {num(g.score().points())} pt · {percent(g.score().accuracy())} · {time(g.millis)}"
                        }
                    }
                }
            }
            h2 { {tr().mastery} }
            p { {tr().explain} }
            for historical in [false, true] {
                details {
                    summary {
                        if historical {
                            {tr().history}
                        } else {
                            {tr().administrative}
                        }
                    }
                    for (id, name) in areas(historical, p.maps) {
                        {
                            let coverage = learning.areas[&(historical, id)];
                            let total = coverage.total;
                            let hits = coverage.ever;
                            let ratio = 100. * hits as f64 / total as f64;
                            rsx! {
                                article {
                                    "{name} · {hits}/{total} · {percent(ratio)}"
                                    goals::Meter { value: hits, total }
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
pub fn Guide() -> Element {
    let mut p = use_context::<Player>();
    let mut finish = move || {
        p.profile.write().settings.tutorial_seen = true;
        p.save();
        p.go(Page::Home);
    };
    rsx! {
        main { class: "reading",
            header { class: "bar",
                strong { "SardiniaGuesser" }
                button { id: "skip", onclick: move |_| finish(), {tr().skip} }
            }
            h1 { {tr().guide} }
            p { {tr().find_place} }
            p { {tr().gesture_tip} }
            p { {tr().score_tip} }
            p { {tr().explore_tip} }
            button { class: "primary", id: "ready", onclick: move |_| finish(), {tr().ready} }
        }
    }
}
#[component]
pub fn About() -> Element {
    let p = use_context::<Player>();
    let version = env!("CARGO_PKG_VERSION");
    rsx! {
        main { class: "reading",
            Bar { label: tr().about,
                span {}
            }
            h1 { "SardiniaGuesser" }
            p { {tr().credits} }
            a { href: "https://github.com/gabrielezed/SardiniaGuesser", "GitHub · SardiniaGuesser" }
            h2 { {tr().maps} }
            p {
                {tr().source}
                a { href: "https://www.istat.it/notizia/confini-delle-unita-amministrative-a-fini-statistici-al-1-gennaio-2018-2/",
                    "ISTAT"
                }
                {tr().license}
                a { href: "{p.maps.atlas.provenance.license_url}", "CC BY 4.0" }
                "."
            }
            p { {tr().method} }
            small {
                "SardiniaGuesser v{version} · "
                {tr().atlas}
                " {p.maps.history.version}"
            }

            h2 { {tr().privacy} }
            section {
                dangerous_inner_html: include_str!("../../../docs/privacy.html")
                    .split("<body>")
                    .nth(1)
                    .unwrap()
                    .split("</body>")
                    .next()
                    .unwrap(),
            }
        }
    }
}
