mod i18n;
use i18n::*;
#[cfg(feature = "dev-fixtures")]
mod fixture;
mod goals;
#[cfg(feature = "dev-fixtures")]
mod historical_fixture;
mod modes;
mod province;
mod study;
use guesser_core::learning::*;
mod play;
#[cfg(feature = "dev-fixtures")]
mod preview;
mod profile;
mod sardinia_map;
mod transfer;

use dioxus::prelude::*;
use guesser_core::{
    geography::GeographicDataset,
    historical::HistoricalDataset,
    play::{Maps, Run},
    progress::*,
};
use modes::*;
use std::sync::OnceLock;

fn main() {
    let launch = dioxus::LaunchBuilder::new();
    #[cfg(feature = "desktop")]
    use dioxus::desktop as native;
    #[cfg(all(feature = "mobile", not(feature = "desktop")))]
    use dioxus::mobile as native;
    #[cfg(any(feature = "desktop", feature = "mobile"))]
    let launch = {
        let config = native::Config::new()
            .with_window(native::WindowBuilder::new().with_title("SardiniaGuesser"))
            .with_custom_index(include_str!("../index.html").to_owned());
        #[cfg(target_os = "windows")]
        let config = config
            .with_icon(
                native::icon_from_memory(include_bytes!("../../../branding/play.png")).unwrap(),
            )
            .with_data_directory(
                std::path::PathBuf::from(
                    std::env::var_os("LOCALAPPDATA").expect("Windows application data"),
                )
                .join("SardiniaGuesser/WebView2"),
            );
        launch.with_cfg(config)
    };
    launch.launch(App);
}
fn atlas() -> &'static GeographicDataset {
    static DATA: OnceLock<GeographicDataset> = OnceLock::new();
    DATA.get_or_init(|| {
        GeographicDataset::from_json(include_str!("../../../data/runtime/sardinia-2026.json"))
            .unwrap()
    })
}
fn maps() -> Maps<'static> {
    static DATA: OnceLock<HistoricalDataset> = OnceLock::new();
    Maps {
        atlas: atlas(),
        history: DATA.get_or_init(|| {
            HistoricalDataset::from_partition_json(
                include_str!("../../../data/runtime/historical-sardinia-2026.json"),
                atlas(),
            )
            .unwrap()
        }),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Home,
    Setup,
    Play,
    End(bool),
    Records,
    Study,
    Mastery,
    Goals,
    Preferences,
    Guide,
    About,
}
#[derive(Clone, Copy)]
struct Player {
    page: Signal<Page>,
    origin: Signal<Page>,
    profile: Signal<Profile>,
    learning: Signal<Learning>,
    earned: Signal<Vec<Goal>>,
    scope: Signal<Scope>,
    run: Signal<Option<Run<'static>>>,
    blocked: Signal<bool>,
    failed: Signal<bool>,
    maps: Maps<'static>,
    seed: Option<u64>,
}
impl Player {
    fn go(mut self, page: Page) {
        let from = *self.page.peek();
        if matches!(page, Page::Setup | Page::Guide | Page::Play)
            && !matches!(from, Page::Setup | Page::Play | Page::End(_))
        {
            self.origin.set(from);
        }
        self.page.set(page);
        document::eval("window.scrollTo(0,0)");
    }
    fn back(mut self) {
        let page = *self.page.peek();
        let origin = *self.origin.peek();
        match page {
            Page::Home => (),
            Page::Play => {
                document::eval("player.askLeave()");
            }
            Page::Setup => self.go(origin),
            Page::End(_) => self.go(self.after_game()),
            Page::Mastery | Page::Goals => self.go(Page::Records),
            Page::About => self.go(Page::Preferences),
            Page::Guide => {
                self.profile.write().settings.tutorial_seen = true;
                self.save();
                self.go(origin);
            }
            Page::Records | Page::Preferences | Page::Study => self.go(Page::Home),
        }
    }
    fn after_game(self) -> Page {
        if *self.origin.peek() == Page::Mastery {
            Page::Mastery
        } else {
            Page::Setup
        }
    }
    fn abandon(mut self) {
        if *self.page.peek() == Page::Play
            && self.run.peek().as_ref().and_then(Run::prompt).is_some()
        {
            document::eval("player.finish()");
            self.go(self.after_game());
            self.run.set(None);
        }
    }
    fn start(self, review: bool) {
        let errors = review.then(|| self.run.read().as_ref().unwrap().game.errors());
        self.launch(errors);
    }
    fn launch(mut self, errors: Option<std::collections::BTreeSet<Target>>) {
        let mut bytes = [0; 8];
        if getrandom::getrandom(&mut bytes).is_err() {
            self.failed.set(true);
            return;
        }
        let id = u64::from_le_bytes(bytes);
        match Run::start(
            self.maps,
            (self.scope)(),
            self.seed.unwrap_or(id),
            errors.as_ref(),
        ) {
            Ok(mut run) => {
                run.game.id = format!("{id:016x}");
                self.run.set(Some(run));
                self.failed.set(false);
                document::eval("player.start()");
                self.go(Page::Play)
            }
            Err(_) => self.failed.set(true),
        }
    }
    fn save(mut self) {
        if (self.blocked)() || self.seed.is_some() {
            return;
        }
        let raw = self.profile.peek().encode();
        // Keep the write alive when the game screen is replaced by the summary.
        dioxus::core::spawn_forever(async move {
            let write = document::eval("return player.save(await dioxus.recv())");
            let sent = write.send(raw);
            if sent.is_err() || !write.join::<bool>().await.unwrap_or(false) {
                self.blocked.set(true);
            }
        });
    }
}

// Fit the Android content container even on WebViews reporting zero CSS insets.
#[cfg(target_os = "android")]
fn fit_android() {
    use dioxus::mobile::wry::WebViewExtAndroid;
    dioxus::mobile::window()
        .webview
        .handle()
        .exec(|env, activity, _| {
            // android.R.id.content
            let fitted = (|| {
                let content = env
                    .call_method(
                        activity,
                        "findViewById",
                        "(I)Landroid/view/View;",
                        &[16908290.into()],
                    )
                    .ok()?
                    .l()
                    .ok()?;
                env.call_method(&content, "setFitsSystemWindows", "(Z)V", &[1u8.into()])
                    .ok()?;
                env.call_method(&content, "requestApplyInsets", "()V", &[])
                    .ok()?;
                Some(())
            })();
            if fitted.is_none() {
                let _ = env.exception_clear();
            }
        });
}

#[component]
fn App() -> Element {
    #[cfg(target_os = "android")]
    use_hook(fit_android);
    rsx! {
        if cfg!(feature="web") {document::Link { rel: "icon", href: asset!("/favicon.png") }}
        style { {include_str!("style.css")} }
        {screen()}
    }
}
fn screen() -> Element {
    #[cfg(feature = "dev-fixtures")]
    match development_mode().as_str() {
        "m0" => {
            return rsx! {
                main { fixture::SyntheticFixture {} }
            };
        }
        "m1" => {
            return rsx! {
                main { preview::AtlasPreview {} }
            };
        }
        _ => {}
    }
    rsx! {
        GameNavigation {}
    }
}

#[component]
fn GameNavigation() -> Element {
    let mut ready = use_signal(|| false);
    let mut profile = use_signal(Profile::default);
    let mut blocked = use_signal(|| false);
    let mut system = use_signal(String::new);
    use_context_provider(|| system);
    let player = Player {
        page: use_signal(|| Page::Home),
        origin: use_signal(|| Page::Home),
        profile,
        learning: use_signal(Learning::default),
        earned: use_signal(Vec::new),
        blocked,
        scope: use_signal(|| Scope::new(Mode::Classic)),
        run: use_signal(|| None),
        failed: use_signal(|| false),
        maps: maps(),
        seed: None,
    };
    #[cfg(feature = "dev-fixtures")]
    let player = use_hook(move || {
        let mut player = player;
        let route = development_mode();
        if let Some(mode) = match route.as_str() {
            "seeded" => Some(Mode::Classic),
            "historical" => Some(Mode::Historical),
            "subregions" => Some(Mode::Subregions),
            "borders" => Some(Mode::Borders),
            _ => None,
        } {
            player.seed = Some(2026);
            if matches!(mode, Mode::Historical | Mode::Subregions) {
                player.maps.history = historical_fixture::geography();
            }
            player.scope.set(Scope::new(mode));
            player.page.set(Page::Setup);
        }
        player
    });
    use_context_provider(|| player);
    #[cfg(target_os = "android")]
    use_effect(move || {
        use dioxus::mobile::wry::WebViewExtAndroid;
        let enabled = (player.page)() != Page::Home;
        dioxus::mobile::window()
            .webview
            .handle()
            .exec(move |env, activity, _| {
                if env
                    .call_method(activity, "setGameBack", "(Z)V", &[(enabled as u8).into()])
                    .is_err()
                {
                    // Plain dx development builds omit the release Activity.
                    let _ = env.exception_clear();
                }
            });
    });
    let mut learning = player.learning;
    use_future(move || async move {
        match document::eval(include_str!("platform.js"))
            .join::<Option<String>>()
            .await
        {
            Ok(None) => {
                if player.seed.is_none() {
                    let mut page = player.page;
                    page.set(Page::Guide);
                }
            }
            Ok(Some(raw)) => {
                if let Some(p) = Profile::decode(&raw) {
                    profile.set(p)
                } else {
                    blocked.set(true)
                }
            }
            Err(_) => blocked.set(true),
        }
        system.set(
            document::eval("return navigator.language || 'it'")
                .join::<String>()
                .await
                .unwrap_or_default(),
        );
        learning.set(Learning::derive(player.maps, &profile.peek()));
        ready.set(true);
    });
    if !ready() {
        return rsx! {
            main { "SardiniaGuesser…" }
        };
    }
    let s = profile.read().settings.clone();
    let page = (player.page)();
    rsx! {
        div {
            class: if cfg!(target_os = "android") { "shell android" } else { "shell" },
            lang: if english() { "en" } else { "it" },
            "data-sound": "{s.sound}",
            "data-volume": "{s.volume}",
            "data-motion": "{s.motion}",
            if blocked() && page != Page::Play {
                p { role: "alert", {tr().storage} }
            }
            if (player.failed)() {
                p { role: "alert", {tr().failed} }
            }
            match page {
                Page::Home => rsx! {
                    Home {}
                },
                Page::Setup => rsx! {
                    Setup {}
                },
                Page::Play => rsx! {
                    play::Play {}
                },
                Page::End(record) => rsx! {
                    profile::End { record }
                },
                Page::Study => rsx! {
                    study::Explore { mastery: false }
                },
                Page::Mastery => rsx! {
                    study::Explore { mastery: true }
                },
                Page::Goals => rsx! {
                    goals::Goals {}
                },
                Page::Records => rsx! {
                    profile::Records {}
                },
                Page::Guide => rsx! {
                    profile::Guide {}
                },
                Page::About => rsx! {
                    profile::About {}
                },
                Page::Preferences => rsx! {
                    profile::Preferences {}
                },
            }
        }
    }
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
