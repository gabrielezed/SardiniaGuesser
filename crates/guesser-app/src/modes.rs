use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Classic,
    Historical,
    Subregions,
    Borders,
}

#[component]
pub fn ModeMenu(on_choose: EventHandler<Mode>) -> Element {
    rsx! {
        main { class: "classic mode-home",
            h1 { "SardiniaGuesser" }
            h2 { "Scegli una modalità" }
            ul { class: "mode-list",
                for (id, name, description, mode, available) in [
                    ("classic", "Classica", "Riconosci i comuni di province e città metropolitane.", Mode::Classic, true),
                    ("historical", "Storica", "Riconosci i comuni delle subregioni storiche.", Mode::Historical, false),
                    ("subregions", "Subregioni", "Riconosci le subregioni storiche sulla mappa.", Mode::Subregions, false),
                    ("borders", "Confini", "Seleziona e nomina i comuni che condividono un confine.", Mode::Borders, crate::atlas().adjacency.is_some()),
                ] {
                    li { key: "{id}",
                        h3 { "{name}" }
                        p { "{description}" }
                        button { id: "mode-{id}", disabled: !available, aria_label: "Gioca a {name}",
                            onclick: move |_| on_choose.call(mode),
                            if available { "Gioca" } else { "In attesa dei dati geografici" }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
pub struct HistoricalSource(pub &'static guesser_core::historical::HistoricalDataset);

impl PartialEq for HistoricalSource {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}
