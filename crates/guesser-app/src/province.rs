//! Dissolve the embedded M/l/z rings on their original millimetre grid.
//! Pairing undirected segments cancels internal boundaries, including enclaves.
use crate::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
type Point = (i64, i64);

fn dissolve(id: guesser_core::geography::GeographicGroupId) -> String {
    let mut edges = BTreeSet::new();
    for town in atlas().group_members(id) {
        for ring in town.geometry.svg_path.split('M').skip(1) {
            let mut values = ring
                .trim_end_matches('z')
                .split(['l', ' '])
                .filter(|s| !s.is_empty())
                .map(|s| (s.parse::<f64>().unwrap() * 1e6).round() as i64);
            let first = (values.next().unwrap(), values.next().unwrap());
            let mut a = first;
            let mut toggle = |a: Point, b: Point| {
                let edge = (a.min(b), a.max(b));
                if a != b && !edges.insert(edge) {
                    edges.remove(&edge);
                }
            };
            while let Some(dx) = values.next() {
                let b = (a.0 + dx, a.1 + values.next().unwrap());
                toggle(a, b);
                a = b;
            }
            toggle(a, first);
        }
    }
    let mut graph: BTreeMap<Point, BTreeSet<Point>> = BTreeMap::new();
    for (a, b) in edges {
        graph.entry(a).or_default().insert(b);
        graph.entry(b).or_default().insert(a);
    }
    let mut path = String::new();
    while let Some((&first, _)) = graph.first_key_value() {
        let mut a = first;
        path.push('M');
        loop {
            write!(path, "{} {} ", a.0 as f64 / 1e6, a.1 as f64 / 1e6).unwrap();
            let b = graph.get_mut(&a).unwrap().pop_first().unwrap();
            graph.get_mut(&b).unwrap().remove(&a);
            for key in [a, b] {
                if graph[&key].is_empty() {
                    graph.remove(&key);
                }
            }
            if b == first {
                break;
            }
            a = b;
        }
        path.push('z');
    }
    path
}

pub fn path(id: u32) -> &'static str {
    static PATHS: OnceLock<BTreeMap<u32, String>> = OnceLock::new();
    &PATHS.get_or_init(|| {
        atlas()
            .groups()
            .iter()
            .map(|g| (g.id.0, dissolve(g.id)))
            .collect()
    })[&id]
}
#[test]
fn all_provinces_have_closed_outlines() {
    for group in atlas().groups() {
        let d = path(group.id.0);
        assert!(d.starts_with('M') && d.ends_with('z'));
        assert_eq!(d.matches('M').count(), d.matches('z').count());
    }
}
