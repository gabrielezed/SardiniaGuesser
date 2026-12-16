use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use geo::{
    BoundingRect, Coord, LineString, MultiPolygon, Polygon, PreparedGeometry, Relate, Validation,
    coordinate_position::CoordPos, dimensions::Dimensions,
};
use guesser_core::geography::{BoundingBox, MunicipalityGeometry};
use serde::Deserialize;

type Point = [i64; 2];
type Ring = Vec<Point>;
type Shape = Vec<Vec<Ring>>;
type Edge = (Point, Point);

#[derive(Deserialize)]
struct FeatureCollection {
    features: Vec<Feature>,
}

#[derive(Deserialize)]
struct Feature {
    properties: Properties,
    geometry: Geometry,
}

#[derive(Deserialize)]
pub struct Properties {
    #[serde(rename = "PRO_COM_T")]
    pub code: String,
    #[serde(rename = "COD_UTS")]
    pub group: u32,
    #[serde(rename = "COMUNE")]
    pub name: String,
}

#[derive(Deserialize)]
#[serde(tag = "type", content = "coordinates")]
enum Geometry {
    Polygon(Vec<Vec<[f64; 2]>>),
    MultiPolygon(Vec<Vec<Vec<[f64; 2]>>>),
}

pub struct Map {
    pub features: BTreeMap<String, (Properties, Shape)>,
}

impl Map {
    pub fn from_json(json: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let collection: FeatureCollection = serde_json::from_str(json)?;
        let mut features = BTreeMap::new();
        for feature in collection.features {
            let code = feature.properties.code.clone();
            let polygons = match feature.geometry {
                Geometry::Polygon(polygon) => vec![polygon],
                Geometry::MultiPolygon(polygons) => polygons,
            };
            let shape = polygons
                .into_iter()
                .map(|polygon| {
                    polygon
                        .into_iter()
                        .map(|ring| normalize_ring(&ring))
                        .collect()
                })
                .collect::<Result<Shape, _>>()
                .map_err(|error| format!("{code}: {error}"))?;
            if shape.is_empty() || shape.iter().any(Vec::is_empty) {
                return Err(format!("{code}: empty geometry").into());
            }
            if features
                .insert(code.clone(), (feature.properties, shape))
                .is_some()
            {
                return Err(format!("Duplicate geometry for {code}").into());
            }
        }
        Ok(Self { features })
    }

    /// Check that generalization retains each shape's polygon and ring counts
    /// and the exact set of neighbours having a shared line segment.
    pub fn compare_topology<'a>(
        &self,
        detailed: &'a Self,
    ) -> Result<BTreeSet<(&'a str, &'a str)>, String> {
        if self.features.len() != detailed.features.len() {
            return Err("Boundary vintages have different feature counts".into());
        }
        for (code, (_, shape)) in &self.features {
            let (_, original) = detailed
                .features
                .get(code)
                .ok_or_else(|| format!("{code}: missing detailed geometry"))?;
            let signature = |shape: &Shape| {
                let mut rings: Vec<_> = shape.iter().map(Vec::len).collect();
                rings.sort_unstable();
                rings
            };
            if signature(shape) != signature(original) {
                return Err(format!("{code}: polygon or interior ring count changed"));
            }
        }
        let neighbours = self.neighbours()?;
        let reference = detailed.neighbours()?;
        if neighbours != reference {
            return Err("Municipal shared-edge adjacency changed".into());
        }
        Ok(reference)
    }

    fn neighbours(&self) -> Result<BTreeSet<(&str, &str)>, String> {
        let mut edges = BTreeMap::<Edge, (&str, bool, bool)>::new();
        let mut neighbours = BTreeSet::new();
        for (code, (_, shape)) in &self.features {
            for ring in shape.iter().flatten() {
                for edge in ring.windows(2) {
                    let forward = edge[0] < edge[1];
                    let key = if forward {
                        (edge[0], edge[1])
                    } else {
                        (edge[1], edge[0])
                    };
                    match edges.entry(key) {
                        std::collections::btree_map::Entry::Vacant(slot) => {
                            slot.insert((code, forward, false));
                        }
                        std::collections::btree_map::Entry::Occupied(mut slot) => {
                            let (other, other_forward, used) = slot.get_mut();
                            if *used || *other == code || *other_forward == forward {
                                return Err(format!("Invalid shared edge for {other} and {code}"));
                            }
                            *used = true;
                            neighbours.insert((*other, code.as_str()));
                        }
                    }
                }
            }
        }
        Ok(neighbours)
    }

    pub fn validate_polygons(&self) -> Result<(), String> {
        let mut shapes = Vec::new();
        for (code, (_, shape)) in &self.features {
            let polygon = as_geo(shape);
            polygon
                .check_validation()
                .map_err(|error| format!("{code}: {error}"))?;
            let rect = polygon
                .bounding_rect()
                .ok_or_else(|| format!("{code}: no bounds"))?;
            shapes.push((code, rect, PreparedGeometry::from(polygon)));
        }
        for (index, (code, rect, geometry)) in shapes.iter().enumerate() {
            for (other, other_rect, other_geometry) in &shapes[..index] {
                if rect.min().x >= other_rect.max().x
                    || other_rect.min().x >= rect.max().x
                    || rect.min().y >= other_rect.max().y
                    || other_rect.min().y >= rect.max().y
                {
                    continue;
                }
                if geometry
                    .relate(other_geometry)
                    .get(CoordPos::Inside, CoordPos::Inside)
                    == Dimensions::TwoDimensional
                {
                    return Err(format!("{code} overlaps {other}"));
                }
            }
        }
        Ok(())
    }

    pub fn bounds(&self) -> Option<BoundingBox> {
        bounds(self.features.values().flat_map(|(_, shape)| points(shape)))
    }

    pub fn runtime_geometry(
        &self,
        code: &str,
        region: BoundingBox,
    ) -> Option<MunicipalityGeometry> {
        let (_, shape) = self.features.get(code)?;
        let projected_bounds = bounds(points(shape))?;
        let origin = [
            (region.min_x * 1000.0).round() as i64,
            (region.max_y * 1000.0).round() as i64,
        ];
        let mut svg_path = String::new();
        for ring in shape.iter().flatten() {
            let [x, y] = ring[0];
            write!(
                svg_path,
                "M{} {}l",
                svg_units(x - origin[0]),
                svg_units(origin[1] - y)
            )
            .unwrap();
            for pair in ring.windows(2).take(ring.len() - 2) {
                write!(
                    svg_path,
                    "{} {} ",
                    svg_units(pair[1][0] - pair[0][0]),
                    svg_units(pair[0][1] - pair[1][1])
                )
                .unwrap();
            }
            svg_path.pop();
            svg_path.push('z');
        }
        Some(MunicipalityGeometry {
            projected_bounds,
            render_bounds: BoundingBox {
                min_x: svg_offset(projected_bounds.min_x - region.min_x),
                min_y: svg_offset(region.max_y - projected_bounds.max_y),
                max_x: svg_offset(projected_bounds.max_x - region.min_x),
                max_y: svg_offset(region.max_y - projected_bounds.min_y),
            },
            svg_path,
        })
    }

    /// The exterior and interior rings must contain exactly the municipal
    /// edges left after cancelling borders shared within this region.
    pub fn matches_dissolve(&self, key: &str, municipal: &Self, codes: &[&str]) -> bool {
        let Some((_, shape)) = self.features.get(key) else {
            return false;
        };
        let mut expected = BTreeSet::new();
        for code in codes {
            for edge in shape_edges(&municipal.features[*code].1) {
                if !expected.remove(&edge) {
                    expected.insert(edge);
                }
            }
        }
        let actual: BTreeSet<_> = shape_edges(shape).collect();
        actual == expected && actual.len() == shape_edges(shape).count()
    }

    pub fn stats(&self) -> (usize, usize, usize) {
        let polygons: Vec<_> = self
            .features
            .values()
            .flat_map(|(_, shape)| shape)
            .collect();
        let rings = polygons.iter().map(|polygon| polygon.len()).sum::<usize>();
        let vertices = polygons
            .iter()
            .flat_map(|polygon| polygon.iter())
            .map(|ring| ring.len() - 1)
            .sum();
        (polygons.len(), rings - polygons.len(), vertices)
    }
}

// Match the renderer's kilometre-scale viewport while retaining millimetre precision.
fn svg_units(millimetres: i64) -> f64 {
    millimetres as f64 / 1_000_000.0
}

pub fn svg_offset(metres: f64) -> f64 {
    svg_units((metres * 1000.0).round() as i64)
}

fn normalize_ring(ring: &[[f64; 2]]) -> Result<Ring, &'static str> {
    if ring.len() < 4
        || ring.first() != ring.last()
        || !ring
            .iter()
            .flatten()
            .all(|coordinate| coordinate.is_finite() && coordinate.abs() < 10_000_000.0)
    {
        return Err("Open, short or invalid polygon ring");
    }
    let ring: Ring = ring
        .iter()
        .map(|point| point.map(|coordinate| (coordinate * 1000.0).round() as i64))
        .collect();
    if ring.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err("Zero-length edge after rounding");
    }
    Ok(ring)
}

fn shape_edges(shape: &Shape) -> impl Iterator<Item = Edge> + '_ {
    shape.iter().flatten().flat_map(|ring| {
        ring.windows(2)
            .map(|pair| (pair[0].min(pair[1]), pair[0].max(pair[1])))
    })
}

fn points(shape: &Shape) -> impl Iterator<Item = Point> + '_ {
    shape.iter().flatten().flatten().copied()
}

fn bounds(mut points: impl Iterator<Item = Point>) -> Option<BoundingBox> {
    let [x, y] = points.next()?;
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (x, y, x, y);
    for [x, y] in points {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    Some(BoundingBox {
        min_x: min_x as f64 / 1000.0,
        min_y: min_y as f64 / 1000.0,
        max_x: max_x as f64 / 1000.0,
        max_y: max_y as f64 / 1000.0,
    })
}

fn as_geo(shape: &Shape) -> MultiPolygon<f64> {
    MultiPolygon::new(
        shape
            .iter()
            .map(|polygon| {
                let mut rings = polygon.iter().map(|ring| {
                    LineString::new(
                        ring.iter()
                            .map(|&[x, y]| Coord {
                                x: x as f64,
                                y: y as f64,
                            })
                            .collect(),
                    )
                });
                Polygon::new(
                    rings.next().expect("checked exterior ring"),
                    rings.collect(),
                )
            })
            .collect(),
    )
}

#[cfg(test)]
#[path = "geometry_tests.rs"]
mod tests;
