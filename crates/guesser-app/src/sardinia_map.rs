use std::collections::BTreeSet;

use dioxus::prelude::*;
use guesser_core::geography::{BoundingBox, GeographicDataset, GeographicGroupId, MunicipalityId};

#[derive(Clone, PartialEq)]
pub struct MapInteraction {
    pub active: BTreeSet<MunicipalityId>,
    pub origin: Option<MunicipalityId>,
    pub found: BTreeSet<MunicipalityId>,
    pub wrong: Option<MunicipalityId>,
    pub revealed: Option<MunicipalityId>,
    pub on_select: Option<EventHandler<MunicipalityId>>,
    pub whole_island: bool,
}

#[derive(Clone, Props)]
pub struct SardiniaMapProps {
    pub dataset: &'static GeographicDataset,
    pub group: Option<GeographicGroupId>,
    pub selected: Option<MunicipalityId>,
    pub framed: Option<MunicipalityId>,
    pub interaction: Option<MapInteraction>,
}

impl PartialEq for SardiniaMapProps {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.dataset, other.dataset)
            && self.group == other.group
            && self.selected == other.selected
            && self.framed == other.framed
            && self.interaction == other.interaction
    }
}

#[allow(non_snake_case)]
pub fn SardiniaMap(props: SardiniaMapProps) -> Element {
    let SardiniaMapProps {
        dataset,
        group,
        selected,
        framed,
        interaction,
    } = props;
    let members: BTreeSet<_> = group
        .into_iter()
        .flat_map(|id| dataset.group_members(id))
        .map(|item| item.id)
        .collect();
    let region = dataset.render_bounds;
    let frame = match &interaction {
        Some(state) => scope_frame(dataset, state),
        None => framed.and_then(|id| dataset.geometry(id)).map_or_else(
            || padded(region),
            |geometry| centered_frame(region, geometry.render_bounds, 9.0),
        ),
    };
    let view_box = svg_bounds(frame);
    let interactive = interaction
        .as_ref()
        .is_some_and(|state| state.on_select.is_some());
    let mut items: Vec<_> = dataset.municipalities().iter().collect();
    items.sort_by_key(|item| match &interaction {
        Some(state)
            if state.origin == Some(item.id)
                || state.found.contains(&item.id)
                || state.revealed == Some(item.id)
                || state.wrong == Some(item.id) =>
        {
            2
        }
        Some(state) => u8::from(state.active.contains(&item.id)),
        None => u8::from(Some(item.id) == selected),
    });

    rsx! {
        svg {
            id: "sardinia-map",
            class: if interaction.is_some() { "atlas-map quiz-map" } else { "atlas-map" },
            role: if interactive { "group" } else { "img" },
            "aria-label": if interaction.is_some() { "Confini comunali della Sardegna" } else { "Municipal boundaries of Sardinia" },
            view_box: "{view_box}",
            preserve_aspect_ratio: "xMidYMid meet",
            g { id: "municipal-boundaries",
                for item in items {
                    {
                        let id = item.id;
                        let class = match &interaction {
                            Some(state) => {
                                choice_class(
                                    state.active.contains(&id),
                                    state.origin == Some(id),
                                    state.found.contains(&id),
                                    state.wrong == Some(id),
                                    state.revealed == Some(id),
                                )
                            }
                            None if Some(id) == selected => "municipality selected",
                            None if members.contains(&id) => "municipality group-member",
                            None => "municipality",
                        };
                        let select = interaction
                            .as_ref()
                            .filter(|state| state.active.contains(&id) && !state.found.contains(&id))
                            .and_then(|state| state.on_select);
                        rsx! {
                            path {
                                key: "{id.0}",
                                id: "municipality-{id.0}",
                                class,
                                d: item.geometry.svg_path.as_str(),
                                fill_rule: "evenodd",
                                vector_effect: "non-scaling-stroke",
                                role: select.map(|_| "button"),
                                "aria-label": select.map(|_| "Seleziona territorio"),
                                tabindex: select.map(|_| "0"),
                                onclick: move |_| {
                                    if let Some(select) = select {
                                        select.call(id);
                                    }
                                },
                                onkeydown: move |event| {
                                    if let Some(select) = select && presses_map_option(event) {
                                        select.call(id);
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}

fn scope_frame(dataset: &GeographicDataset, state: &MapInteraction) -> BoundingBox {
    let bounds = (!state.whole_island)
        .then(|| {
            state
                .active
                .iter()
                .copied()
                .chain(state.origin)
                .filter_map(|id| dataset.geometry(id))
                .map(|geometry| geometry.render_bounds)
                .reduce(BoundingBox::union)
        })
        .flatten()
        .unwrap_or(dataset.render_bounds);
    padded(bounds)
}

pub(crate) fn choice_class(
    active: bool,
    origin: bool,
    correct: bool,
    wrong: bool,
    revealed: bool,
) -> &'static str {
    if origin {
        "municipality origin"
    } else if correct {
        "municipality correct"
    } else if wrong {
        "municipality wrong"
    } else if revealed {
        "municipality revealed"
    } else if active {
        "municipality active"
    } else {
        "municipality inactive"
    }
}

pub(crate) fn presses_map_option(event: KeyboardEvent) -> bool {
    if event.key() == Key::Enter || event.key() == Key::Character(" ".into()) {
        event.prevent_default();
        !event.is_auto_repeating()
    } else {
        false
    }
}

pub(crate) fn stop_repeated_activation(event: KeyboardEvent) {
    if event.is_auto_repeating()
        && (event.key() == Key::Enter || event.key() == Key::Character(" ".into()))
    {
        event.prevent_default();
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
    fn centered_preview_frames_all_official_bounds() {
        let atlas = crate::atlas();
        let region = padded(atlas.render_bounds);
        for item in atlas.municipalities() {
            let target = item.geometry.render_bounds;
            let frame = centered_frame(atlas.render_bounds, target, 9.0);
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
            assert!(frame.height() + 1e-8 >= region.height() / 9.0);
        }
    }

    #[test]
    fn quiz_frame_contains_disconnected_choices_and_origin() {
        let atlas = crate::atlas();
        let id = |name| {
            atlas
                .municipalities()
                .iter()
                .find(|item| item.name == name)
                .unwrap()
                .id
        };
        let mut state = MapInteraction {
            active: BTreeSet::from([id("La Maddalena"), id("Baradili")]),
            origin: Some(id("Carloforte")),
            found: BTreeSet::new(),
            wrong: None,
            revealed: None,
            on_select: None,
            whole_island: false,
        };
        let local = scope_frame(atlas, &state);
        for id in state.active.iter().copied().chain(state.origin) {
            assert!(local.contains(atlas.geometry(id).unwrap().render_bounds));
        }
        state.whole_island = true;
        let island = scope_frame(atlas, &state);
        assert!(island.contains(atlas.render_bounds));
        assert!(island.height() > local.height());
    }
}
