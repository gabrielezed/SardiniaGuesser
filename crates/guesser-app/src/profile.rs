use crate::*;
fn time(ms: u64) -> String {
    format!("{}:{:02},{:01}", ms / 60000, ms / 1000 % 60, ms / 100 % 10)
}
fn percent(value: f64) -> String {
    format!("{:.1}%", value).replace('.', ",")
}

#[component]
fn Stat(label: &'static str, value: String) -> Element {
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
            section { class: "celebrate",
                span { class: "badge",
                    Icon { name: "check" }
                }
                h1 {
                    if game.review {
                        "Ripasso concluso"
                    } else {
                        "Partita conclusa"
                    }
                }
                p { "{area_name(&game.key.scope)}" }
                strong { class: "points", "{s.points()} punti" }
                if record {
                    div { class: "record", "Nuovo record personale" }
                }
            }
            div { class: "stats",
                Stat { label: "Precisione", value: percent(s.accuracy()) }
                Stat { label: "Tempo", value: time(game.millis) }
                Stat { label: "Migliore serie", value: s.best.to_string() }
                Stat {
                    label: "Territori al primo colpo",
                    value: format!("{} / {}", s.correct, s.evaluated),
                }
            }
            if game.key.scope.mode == Mode::Borders {
                p {
                    "Tutti i {s.evaluated} confinanti indicati sono stati trovati, inclusi i tentativi successivi."
                }
            }
            details {
                summary { "Territori della partita" }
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
                                    strong { class: "success", "Giusto" }
                                } else {
                                    strong { class: "error", "Errore iniziale" }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "actions",
                button { class: "primary", onclick: move |_| p.start(false),
                    "Rigioca con le stesse aree"
                }
                button {
                    id: "review",
                    disabled: s.correct == s.evaluated,
                    onclick: move |_| p.start(true),
                    "Ripassa gli errori ({s.evaluated-s.correct})"
                }
                if game.key.scope.mode != Mode::Subregions {
                    button { onclick: move |_| p.go(Page::Setup), "Cambia aree" }
                }
                button { onclick: move |_| p.go(Page::Home), "Torna alle modalità" }
            }
        }
    }
}

#[component]
pub fn Preferences() -> Element {
    let mut p = use_context::<Player>();
    let s = p.profile.read().settings.clone();
    let mut confirm = use_signal(|| false);
    let version = env!("CARGO_PKG_VERSION");
    rsx! {
        main {
            Bar { label: "Impostazioni",
                span {}
            }
            h1 { "Esperienza di gioco" }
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
                "Effetti sonori"
            }
            label { class: "area",
                "Volume · {s.volume}%"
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
                "Animazioni"
            }
            h2 { "Cartografia" }
            p {
                "Confini e denominazioni "
                a { href: "https://www.istat.it/notizia/confini-delle-unita-amministrative-a-fini-statistici-al-1-gennaio-2018-2/", "ISTAT" }
                " · 1 gennaio 2026. Adattamento di SardiniaGuesser, licenza "
                a { href: "{p.maps.atlas.provenance.license_url}", "CC BY 4.0" }
                "."
            }
            p {
                "Le 42 subregioni sono indicative. A ogni comune è assegnata un’area convenzionale, unendo i territori comunali contemporanei. I confini storici reali possono variare."
            }
            small { "SardiniaGuesser v{version} · Atlante {p.maps.history.version}" }
            h2 { "Dati personali" }
            p { "Partite e preferenze restano su questo dispositivo." }
            if confirm() {
                strong { "Eliminare tutti i record, i progressi e lo storico?" }
                nav {
                    button { onclick: move |_| confirm.set(false), "Annulla" }
                    button {
                        class: "error",
                        id: "confirm",
                        onclick: move |_| {
                            p.profile.write().games.clear();
                            p.run.set(None);
                            p.save();
                            confirm.set(false);
                        },
                        "Sì, elimina tutto"
                    }
                }
            } else {
                button {
                    id: "reset",
                    disabled: p.profile.read().games.is_empty(),
                    onclick: move |_| confirm.set(true),
                    "Azzera statistiche"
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
    let towns = profile.recognized(false, &version);
    let regions = profile.recognized(true, &version);
    let mut totals = Score::default();
    for game in games {
        let s = game.score();
        totals.evaluated += s.evaluated;
        totals.correct += s.correct;
        totals.best = totals.best.max(s.best);
    }
    let records = profile.records();
    let filtered: Vec<_> = records
        .iter()
        .filter(|(k, _)| mode().is_empty() || mode() == title(k.scope.mode))
        .collect();
    let matches = |k: &RecordKey| area().is_empty() || area() == area_name(&k.scope);
    rsx! {
        main { class: "records",
            Bar { label: "I miei record",
                span {}
            }
            h1 { "I tuoi progressi" }
            div { class: "stats",
                Stat { label: "Partite concluse", value: games.len().to_string() }
                Stat {
                    label: "Precisione",
                    value: if games.is_empty() { "—".to_string() } else { percent(totals.accuracy()) },
                }
                Stat { label: "Migliore serie", value: totals.best.to_string() }
                Stat { label: "Comuni", value: format!("{} / 377", towns.len()) }
                Stat {
                    label: "Subregioni",
                    value: format!("{} / 42", regions.len()),
                }
            }
            if games.is_empty() {
                p { "Completa la prima partita per vedere qui i tuoi record." }
            } else {
                h2 { "Record personali" }
                nav {
                    select {
                        aria_label: "Modalità",
                        onchange: move |e| {
                            mode.set(e.value());
                            area.set(String::new())
                        },
                        option { value: "", "Tutte le modalità" }
                        for m in MODES {
                            option { value: title(m), "{title(m)}" }
                        }
                    }
                    select {
                        aria_label: "Aree",
                        value: area(),
                        onchange: move |e| area.set(e.value()),
                        option { value: "", "Tutte le aree" }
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
                    p { "Nessun record per questa selezione." }
                }
                for (key, b) in filtered.into_iter().filter(|(k, _)| matches(k)) {
                    article {
                        strong { "{title(key.scope.mode)} · {area_name(&key.scope)}" }
                        if key.dataset != version || key.rules != 1 {
                            small { "Atlante {key.dataset} · Regole {key.rules}" }
                        }
                        p {
                            "{b.points} punti · {percent(b.accuracy)} in {time(b.time)} · Serie {b.streak}"
                        }
                        small {
                            "Tempo perfetto: "
                            if let Some(t) = b.perfect {
                                "{time(t)}"
                            } else {
                                "—"
                            }
                        }
                    }
                }
                h2 { "Ultime partite" }
                for g in games.iter().rev().take(5) {
                    article {
                        strong {
                            if g.review {
                                "Ripasso · "
                            }
                            "{title(g.key.scope.mode)} · {area_name(&g.key.scope)}"
                        }
                        small {
                            "{g.date.get(..10).unwrap_or_default()} · {g.score().points()} pt · {percent(g.score().accuracy())} · {time(g.millis)}"
                        }
                    }
                }
            }
            h2 { "Padronanza geografica" }
            p {
                "Comuni riconosciuti al primo tentativo almeno una volta, anche nei ripassi. È il progresso registrato dal gioco, non una misura della conoscenza permanente."
            }
            for historical in [false, true] {
                details {
                    summary {
                        if historical {
                            "Subregioni storiche"
                        } else {
                            "Province e città metropolitane"
                        }
                    }
                    for (id, name) in areas(historical, p.maps) {
                        {
                            let mut s = Scope::new(
                                if historical { Mode::Historical } else { Mode::Classic },
                            );
                            s.areas.insert(id);
                            let pool = p.maps.pool(&s).unwrap();
                            let hits = pool.iter().filter(|m| towns.contains(&m.0)).count();
                            let ratio = 100. * hits as f64 / pool.len() as f64;
                            rsx! {
                                article {
                                    "{name} · {hits}/{pool.len()} · {percent(ratio)}"
                                    div { class: "track",
                                        div { style: "width:{ratio}%" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
