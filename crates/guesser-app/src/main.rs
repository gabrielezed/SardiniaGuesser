mod classic;
#[cfg(feature = "dev-fixtures")]
mod fixture;
#[cfg(feature = "dev-fixtures")]
mod preview;
mod sardinia_map;

use std::sync::OnceLock;

use dioxus::prelude::*;
use guesser_core::geography::GeographicDataset;

const ATLAS: &str = include_str!("../../../data/runtime/sardinia-2026.json");
static DATASET: OnceLock<GeographicDataset> = OnceLock::new();

fn main() {
    let launch = dioxus::LaunchBuilder::new();
    #[cfg(feature = "desktop")]
    use dioxus::desktop as native;
    #[cfg(all(feature = "mobile", not(feature = "desktop")))]
    use dioxus::mobile as native;
    #[cfg(any(feature = "desktop", feature = "mobile"))]
    let launch = launch.with_cfg(
        native::Config::new()
            .with_window(native::WindowBuilder::new().with_title("SardiniaGuesser"))
            .with_custom_index(include_str!("../index.html").to_owned()),
    );
    launch.launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        style { {include_str!("style.css")} }
        {screen()}
    }
}

fn atlas() -> &'static GeographicDataset {
    DATASET.get_or_init(|| GeographicDataset::from_json(ATLAS).expect("validated embedded atlas"))
}

fn screen() -> Element {
    #[cfg(feature = "dev-fixtures")]
    match development_mode().as_str() {
        "m0" => return rsx! { main { fixture::SyntheticFixture {} } },
        "m1" => return rsx! { preview::AtlasPreview {} },
        "seeded" => return rsx! { classic::ClassicGame { seed: Some(2026) } },
        _ => {}
    }
    rsx! { classic::ClassicGame { seed: None } }
}

#[cfg(all(feature = "dev-fixtures", target_arch = "wasm32"))]
fn development_mode() -> String {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .and_then(|query| query.strip_prefix("?dev=").map(str::to_owned))
        .unwrap_or_default()
}

#[cfg(all(feature = "dev-fixtures", not(target_arch = "wasm32")))]
fn development_mode() -> String {
    std::env::var("SARDINIA_DEV")
        .unwrap_or_else(|_| option_env!("SARDINIA_DEV").unwrap_or_default().into())
}
