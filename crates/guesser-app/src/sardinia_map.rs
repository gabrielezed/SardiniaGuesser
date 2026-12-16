use std::collections::BTreeSet;

use dioxus::prelude::*;
use guesser_core::geography::{BoundingBox, GeographicDataset, GeographicGroupId, MunicipalityId};

#[derive(Clone, PartialEq)]
pub struct MapInteraction {
    pub origin: MunicipalityId,
    pub found: BTreeSet<MunicipalityId>,
    pub revealed: BTreeSet<MunicipalityId>,
    pub on_select: EventHandler<MunicipalityId>,
}

#[derive(Clone, Props)]
pub struct SardiniaMapProps {
    pub dataset: &'static GeographicDataset,
    pub group: Option<GeographicGroupId>,
    pub selected: Option<MunicipalityId>,
    pub framed: Option<MunicipalityId>,
    pub classic: bool,
    pub interaction: Option<MapInteraction>,
}

impl PartialEq for SardiniaMapProps {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.dataset, other.dataset)
            && self.group == other.group
            && self.selected == other.selected
            && self.framed == other.framed
            && self.classic == other.classic
            && self.interaction == other.interaction
    }
}

/// A label-free SVG shared by the diagnostic preview and Classic questions.
#[allow(non_snake_case)]
pub fn SardiniaMap(props: SardiniaMapProps) -> Element {
    let SardiniaMapProps {
        dataset,
        group,
        selected,
        framed,
        classic,
        interaction,
    } = props;
    let members: BTreeSet<_> = group
        .into_iter()
        .flat_map(|id| dataset.group_members(id))
        .map(|item| item.id)
        .collect();
    let region = dataset.render_bounds;
    let target = framed
        .and_then(|id| dataset.geometry(id))
        .map(|geometry| geometry.render_bounds);
    let frame = match target {
        Some(bounds) => centered_frame(region, bounds, if classic { 3.2 } else { 9.0 }),
        None => padded(region),
    };
    let view_box = svg_bounds(frame);
    let on_select = interaction.as_ref().map(|state| state.on_select);
    let overview_box = svg_bounds(padded(region));
    // Draw the selected outline last so adjacent strokes cannot cover it.
    let items = dataset
        .municipalities()
        .iter()
        .filter(|item| Some(item.id) != selected)
        .chain(selected.and_then(|id| dataset.municipality(id)));
    rsx! {
        svg {
            id: "sardinia-map",
            class: "atlas-map",
            role: if interaction.is_some() { "group" } else { "img" },
            "aria-label": if classic { "Confini comunali della Sardegna" } else { "Municipal boundaries of Sardinia" },
            view_box: "{view_box}",
            preserve_aspect_ratio: "xMidYMid meet",
            g { id: "municipal-boundaries",
                for item in items {
                    {
                        let id = item.id;
                        let class = if Some(id) == selected { "municipality selected" }
                            else if interaction.as_ref().is_some_and(|state| state.origin == id) { "municipality origin" }
                            else if interaction.as_ref().is_some_and(|state| state.found.contains(&id)) { "municipality found" }
                            else if interaction.as_ref().is_some_and(|state| state.revealed.contains(&id)) { "municipality revealed" }
                            else if members.contains(&id) { "municipality group-member" }
                            else { "municipality" };
                        let select = on_select.filter(|_| interaction.as_ref().is_some_and(|state| state.origin != id));
                        let bounds = item.geometry.render_bounds;
                        let visible = bounds.min_x <= frame.max_x && bounds.max_x >= frame.min_x
                            && bounds.min_y <= frame.max_y && bounds.max_y >= frame.min_y;
                        rsx! {
                            path {
                                key: "{id.0}",
                                id: "municipality-{id.0}",
                                class,
                                d: item.geometry.svg_path.as_str(),
                                fill_rule: "evenodd",
                                vector_effect: "non-scaling-stroke",
                                role: select.map(|_| "button"),
                                "aria-label": select.map(|_| "Seleziona comune"),
                                "aria-pressed": select.map(|_| Some(id) == selected),
                                tabindex: select.map(|_| if visible { "0" } else { "-1" }),
                                onclick: move |_| if let Some(select) = select { select.call(id); },
                                onkeydown: move |event| {
                                    if let Some(select) = select
                                        && (event.key() == Key::Enter || event.key() == Key::Character(" ".into()))
                                    {
                                        event.prevent_default();
                                        select.call(id);
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
        if let Some(bounds) = target.filter(|_| classic) {
            svg {
                class: "atlas-overview",
                role: if interaction.is_some() { "group" } else { "img" },
                "aria-label": "Posizione del comune nella Sardegna",
                view_box: "{overview_box}",
                r#use { href: "#municipal-boundaries" }
                circle {
                    cx: "{(bounds.min_x + bounds.max_x) / 2.0}",
                    cy: "{(bounds.min_y + bounds.max_y) / 2.0}",
                    r: "19",
                    vector_effect: "non-scaling-stroke",
                }
            }
        }
    }
}

pub(crate) fn svg_bounds(bounds: BoundingBox) -> String {
    format!(
        "{} {} {} {}",
        bounds.min_x,
        bounds.min_y,
        bounds.width(),
        bounds.height()
    )
}

pub(crate) fn padded(region: BoundingBox) -> BoundingBox {
    let margin = region.height() * 0.025;
    BoundingBox {
        min_x: region.min_x - margin,
        min_y: region.min_y - margin,
        max_x: region.max_x + margin,
        max_y: region.max_y + margin,
    }
}

/// Keep the regional aspect ratio and center the complete target extent.
pub(crate) fn centered_frame(
    region: BoundingBox,
    target: BoundingBox,
    max_zoom: f64,
) -> BoundingBox {
    let region = padded(region);
    let scale = (1.45 * (target.width() / region.width()).max(target.height() / region.height()))
        .clamp(1.0 / max_zoom, 1.0);
    let x = target.min_x + target.width() / 2.0;
    let y = target.min_y + target.height() / 2.0;
    let half_width = region.width() * scale / 2.0;
    let half_height = region.height() * scale / 2.0;
    BoundingBox {
        min_x: x - half_width,
        min_y: y - half_height,
        max_x: x + half_width,
        max_y: y + half_height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_frames_all_official_bounds_and_keeps_more_context_than_the_preview() {
        let atlas = crate::atlas();
        let region = padded(atlas.render_bounds);
        for item in atlas.municipalities() {
            let target = item.geometry.render_bounds;
            let frame = centered_frame(atlas.render_bounds, target, 3.2);
            let preview = centered_frame(atlas.render_bounds, target, 9.0);
            let close = |a: f64, b: f64| (a - b).abs() < 1e-8;
            assert!(frame.contains(target), "{}", item.name);
            assert!(close(
                frame.min_x + frame.max_x,
                target.min_x + target.max_x
            ));
            assert!(close(
                frame.min_y + frame.max_y,
                target.min_y + target.max_y
            ));
            assert!(close(
                frame.width() / frame.height(),
                region.width() / region.height()
            ));
            assert!(frame.height() + 1e-8 >= region.height() / 3.2);
            assert!(frame.height() + 1e-8 >= preview.height());
        }
    }
}
