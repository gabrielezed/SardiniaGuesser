use dioxus::prelude::*;
use guesser_core::fixture_character_count;

#[component]
pub fn SyntheticFixture() -> Element {
    let mut input = use_signal(String::new);
    let mut result = use_signal(|| None);

    rsx! {

        div { class: "synthetic-fixture",

            figure {
                svg {
                    role: "img",
                    "aria-label": "Non-geographic fixture",
                    view_box: "0 0 240 120",
                    rect {
                        x: "32",
                        y: "20",
                        width: "80",
                        height: "80",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "4",
                    }
                    circle {
                        cx: "167",
                        cy: "60",
                        r: "40",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "4",
                    }
                }
                figcaption { "Non-geographic SVG fixture" }
            }
            form {
                onsubmit: move |event| {
                    event.prevent_default();
                    result.set(Some(fixture_character_count(&input.read())));
                },
                label { r#for: "fixture-input", "Text to count" }
                input {
                    id: "fixture-input",
                    name: "fixture-input",
                    r#type: "text",
                    value: "{input}",
                    oninput: move |event| input.set(event.value()),
                }
                button { r#type: "submit", "Count characters" }
            }
            output { id: "fixture-result", aria_live: "polite",
                if let Some(count) = result() {
                    "Character count (trimmed): {count}"
                }
            }
        }
    }
}
