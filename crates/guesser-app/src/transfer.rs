use crate::*;
use guesser_core::backup::Backup;

#[cfg(target_os = "windows")]
async fn document_file(data: Option<String>) -> Option<String> {
    use std::io::Read;
    let dialog = rfd::FileDialog::new().add_filter("JSON", &["json"]);
    if let Some(raw) = data {
        let path = dialog.set_file_name("SardiniaGuesser.json").save_file()?;
        std::fs::write(path, raw).ok()?;
        Some(String::new())
    } else {
        let mut raw = String::new();
        std::fs::File::open(dialog.pick_file()?)
            .ok()?
            .take(8_388_609)
            .read_to_string(&mut raw)
            .ok()?;
        Some(raw)
    }
}

#[cfg(not(target_os = "windows"))]
async fn document_file(data: Option<String>) -> Option<String> {
    let task = document::eval(include_str!("documents.js"));
    task.send(data).ok()?;
    task.join::<Option<String>>().await.ok().flatten()
}

#[component]
pub fn Panel(recovery: Signal<bool>) -> Element {
    let mut p = use_context::<Player>();
    let mut pending = use_signal(|| None::<Backup>);
    let mut status = use_signal(|| "");
    let mut busy = use_signal(|| false);
    let mut recovery = recovery;
    use_future(move || async move {
        recovery.set(
            document::eval("return player.recover()!=null")
                .join::<bool>()
                .await
                .unwrap_or(false),
        );
    });
    let read = move |undo: bool| async move {
        busy.set(true);
        let raw = if undo {
            document::eval("return player.recover()")
                .join::<String>()
                .await
                .ok()
        } else {
            document_file(None).await
        };
        let parsed = raw
            .filter(|s| s.len() <= 8_388_608)
            .and_then(|s| Backup::parse(&s, p.maps));
        status.set(if parsed.is_some() { "" } else { tr().invalid });
        pending.set(parsed);
        busy.set(false);
    };
    let locked = busy() || (p.blocked)();
    rsx! {
        h2 { {tr().backup} }
        p { {tr().transfer_tip} }
        if let Some(b) = pending.read().as_ref() {
            article {
                strong {
                    {tr().completed}
                    " · {b.profile.games.len()} · "
                    {date(&b.exported_at)}
                }
                small { "{b.dataset}" }
                p { {tr().warning} }
                nav {
                    button { class: "dismiss", disabled: busy(), onclick: move |_| pending.set(None), {tr().cancel} }
                    button {
                        id: "replace",
                        disabled: locked,
                        class: "primary",
                        onclick: move |_| {
                            let Some(b) = pending.take() else { return };
                            busy.set(true);
                            let current = p.profile.peek().encode();
                            let labels=tr();
                            dioxus::core::spawn_forever(async move {
                                let write = document::eval(
                                    "const [next,old]=await dioxus.recv();return player.replace(next,old)",
                                );
                                let ok = write.send((b.profile.encode(), current)).is_ok()
                                    && write.join::<bool>().await.unwrap_or(false);
                                if ok {
                                    p.learning.set(Learning::derive(p.maps, &b.profile));
                                    p.profile.set(b.profile);
                                    p.run.set(None);
                                    p.earned.set(vec![]);
                                }
                                if let Ok(mut lock)=busy.try_write() {
                                    *lock=false;
                                    if ok { recovery.set(true); }
                                    status.set(if ok { labels.restored } else { labels.invalid });
                                }
                            });
                        },
                        {tr().replace}
                    }
                }
            }
        } else {
            nav {
                button {
                    id: "export",
                    disabled: busy(),
                    onclick: move |_| async move {
                        busy.set(true);
                        let when = document::eval("return new Date().toISOString()")
                            .join::<String>()
                            .await;
                        let result = if let Ok(exported_at) = when {
                            let b = Backup {
                                exported_at,
                                dataset: p.maps.version(),
                                profile: (p.profile)(),
                            };
                            document_file(Some(b.encode())).await
                        } else {
                            None
                        };
                        status.set(if result.is_some() { tr().sent } else { tr().invalid });
                        busy.set(false);
                    },
                    {tr().export}
                }
                button {
                    id: "import",
                    disabled: locked,
                    onclick: move |_| read(false),
                    {tr().import}
                }
                if recovery() {
                    button {
                        id: "undo",
                        disabled: locked,
                        onclick: move |_| read(true),
                        {tr().undo}
                    }
                }
            }
        }
        p { role: "status", "{status}" }
    }
}
