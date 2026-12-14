use std::collections::BTreeSet;

use dioxus::prelude::*;
use guesser_core::geography::{BoundingBox, GeographicDataset, GeographicGroupId, MunicipalityId};

#[derive(Clone, Props)]
pub struct SardiniaMapProps {
    pub dataset: &'static GeographicDataset,
    pub group: Option<GeographicGroupId>,
    pub selected: Option<MunicipalityId>,
    pub framed: Option<MunicipalityId>,
}

impl PartialEq for SardiniaMapProps {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.dataset, other.dataset)
            && self.group == other.group
            && self.selected == other.selected
            && self.framed == other.framed
    }
}

/// A label-free SVG shared by the diagnostic preview and future question screens.
#[allow(non_snake_case)]
pub fn SardiniaMap(props: SardiniaMapProps) -> Element {
    let SardiniaMapProps {
        dataset,
        group,
        selected,
        framed,
    } = props;
    let members: BTreeSet<_> = group
        .into_iter()
        .flat_map(|id| dataset.group_members(id))
        .map(|item| item.id)
        .collect();
    let region = dataset.render_bounds;
    let view_box = match framed.and_then(|id| dataset.geometry(id)) {
        Some(geometry) => centered_frame(region, geometry.render_bounds),
        None => padded(region),
    };
    let view_box = format!(
        "{} {} {} {}",
        view_box.min_x,
        view_box.min_y,
        view_box.width(),
        view_box.height()
    );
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
            role: "img",
            "aria-label": "Municipal boundaries of Sardinia",
            view_box: "{view_box}",
            preserve_aspect_ratio: "xMidYMid meet",
            for item in items {
                path {
                    key: "{item.id.0}",
                    id: "municipality-{item.id.0}",
                    "data-municipality": "{item.id.0}",
                    class: if Some(item.id) == selected { "municipality selected" }
                        else if members.contains(&item.id) { "municipality group-member" }
                        else { "municipality" },
                    d: item.geometry.svg_path.as_str(),
                    fill_rule: "evenodd",
                    vector_effect: "non-scaling-stroke",
                }
            }
        }
    }
}

fn padded(region: BoundingBox) -> BoundingBox {
    let margin = region.height() * 0.025;
    BoundingBox {
        min_x: region.min_x - margin,
        min_y: region.min_y - margin,
        max_x: region.max_x + margin,
        max_y: region.max_y + margin,
    }
}

/// Prototype default. Keep the region's aspect ratio and allow at most 9× zoom.
fn centered_frame(region: BoundingBox, target: BoundingBox) -> BoundingBox {
    let region = padded(region);
    let scale = (1.45 * (target.width() / region.width()).max(target.height() / region.height()))
        .clamp(1.0 / 9.0, 1.0);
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
