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
                    ("classic", "Classica", "Trova sulla mappa i comuni delle aree selezionate.", Mode::Classic, true),
                    ("historical", "Storica", "Trova i comuni delle subregioni storiche selezionate.", Mode::Historical, false),
                    ("subregions", "Subregioni", "Trova sulla mappa la subregione indicata.", Mode::Subregions, false),
                    ("borders", "Confini", "Trova uno alla volta i comuni confinanti indicati.", Mode::Borders, crate::atlas().adjacency.is_some()),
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
