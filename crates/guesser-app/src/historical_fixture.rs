use std::sync::OnceLock;

use guesser_core::{
    geography::{BoundingBox, MunicipalityGeometry},
    historical::{
        HistoricalDataset, HistoricalGeometry, HistoricalRegion, HistoricalRegionId, Membership,
        Review,
    },
};

pub fn geography() -> &'static HistoricalDataset {
    static DATA: OnceLock<HistoricalDataset> = OnceLock::new();
    DATA.get_or_init(|| {
        let atlas = crate::atlas();
        let source = "Synthetic development fixture";
        let mut data = HistoricalDataset {
            version: "fixture-1".into(),
            render_bounds: atlas.render_bounds,
            regions: Vec::new(),
            memberships: Vec::new(),
            geometries: Vec::new(),
        };
        for (index, (name, x, y)) in [
            ("Area Campione Nord", 100., 55.),
            ("Area Campione Sud", 105., 190.),
        ]
        .into_iter()
        .enumerate()
        {
            let id = HistoricalRegionId(index as u32 + 1);
            let bounds = BoundingBox {
                min_x: x,
                min_y: y,
                max_x: x + 24.,
                max_y: y + 24.,
            };
            data.regions.push(HistoricalRegion {
                id,
                name: name.into(),
                aliases: Vec::new(),
                parent: None,
                aggregate: false,
                source: source.into(),
                review: Review::Approved,
            });
            data.geometries.push(HistoricalGeometry {
                region: id,
                geometry: MunicipalityGeometry {
                    projected_bounds: bounds,
                    render_bounds: bounds,
                    svg_path: format!("M{x} {y}h24v24h-24z"),
                },
                source: source.into(),
                method: "Synthetic squares".into(),
                review: Review::Approved,
            });
            for municipality in &atlas.municipalities()[index..index + 2] {
                data.memberships.push(Membership {
                    region: id,
                    municipality: municipality.id,
                    source: source.into(),
                    rationale: "Overlapping test memberships".into(),
                    review: Review::Approved,
                });
            }
        }
        data.validate(atlas)
            .expect("valid synthetic historical fixture");
        data
    })
}
