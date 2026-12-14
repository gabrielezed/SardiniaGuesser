mod fixture;
mod sardinia_map;

use std::sync::OnceLock;

use dioxus::prelude::*;
use guesser_core::geography::{GeographicDataset, GeographicGroupId, MunicipalityId};

use crate::fixture::SyntheticFixture;
use crate::sardinia_map::SardiniaMap;

const ATLAS: &str = include_str!("../../../data/runtime/sardinia-2026.json");
static DATASET: OnceLock<GeographicDataset> = OnceLock::new();

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let dataset = DATASET
        .get_or_init(|| GeographicDataset::from_json(ATLAS).expect("validated embedded atlas"));
    let mut group = use_signal(|| None::<GeographicGroupId>);
    let mut selected = use_signal(|| None::<MunicipalityId>);
    let mut framed = use_signal(|| None::<MunicipalityId>);
    let mut options = match group() {
        Some(id) => dataset.group_members(id),
        None => dataset.municipalities().iter().collect(),
    };
    options.sort_by_key(|item| item.name.as_str());

    let group_value = group().map_or_else(String::new, |id| id.0.to_string());
    let municipality_value = selected().map_or_else(String::new, |id| id.0.to_string());
    let group_name = group()
        .and_then(|id| dataset.group(id))
        .map_or("All Sardinia", |item| &item.name);
    let date = &dataset.provenance.reference_date;
    let schema = dataset.schema_version;
    let count = dataset.municipalities().len();
    rsx! {
        style { {include_str!("style.css")} }
        main {
            h1 { "SardiniaGuesser" }
            div { class: "atlas",
                section { class: "atlas-controls", aria_labelledby: "preview-title",
                    h2 { id: "preview-title", "Geographic preview" }
                    label { r#for: "geographic-group", "Administrative area" }
                    select {
                        id: "geographic-group",
                        value: "{group_value}",
                        onchange: move |event| {
                            group.set(event.value().parse().ok().map(GeographicGroupId));
                            selected.set(None);
                            framed.set(None);
                        },
                        option { value: "", "All Sardinia" }
                        for item in dataset.groups() {
                            option { value: "{item.id.0}", "{item.name}" }
                        }
                    }
                    label { r#for: "municipality", "Municipality" }
                    select {
                        id: "municipality",
                        value: "{municipality_value}",
                        onchange: move |event| {
                            selected.set(event.value().parse().ok().map(MunicipalityId));
                            framed.set(None);
                        },
                        option { value: "", "Choose a municipality" }
                        for item in options {
                            option { key: "{item.id.0}", value: "{item.id.0}", "{item.name}" }
                        }
                    }
                    div { class: "atlas-actions",
                        button {
                            id: "center-municipality",
                            disabled: selected().is_none(),
                            onclick: move |_| framed.set(selected()),
                            "Center municipality"
                        }
                        button {
                            id: "reset-map",
                            onclick: move |_| {
                                group.set(None);
                                selected.set(None);
                                framed.set(None);
                            },
                            "Reset map"
                        }
                    }
                    output { id: "atlas-diagnostics", aria_live: "polite",
                        "{count} municipalities · {group_name} · ISTAT {date} · schema {schema}"
                    }
                }
                figure { class: "atlas-figure",
                    SardiniaMap { dataset, group: group(), selected: selected(), framed: framed() }
                    figcaption {
                        "Source: "
                        a {
                            href: "https://www.istat.it/notizia/confini-delle-unita-amministrative-a-fini-statistici-al-1-gennaio-2018-2/",
                            "Istat administrative boundaries"
                        }
                        " and "
                        a {
                            href: "https://www.istat.it/classificazione/codici-dei-comuni-delle-province-e-delle-regioni/",
                            "territorial codes"
                        }
                        ", {date}, "
                        a { href: "{dataset.provenance.license_url}", "CC BY 4.0" }
                        ". Adapted for SardiniaGuesser."
                    }
                }
            }
            details { id: "synthetic-fixture",
                summary { "M0 synthetic fixture" }
                SyntheticFixture {}
            }
        }
    }
}
