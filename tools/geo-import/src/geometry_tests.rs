use super::*;

fn square(x: i64, y: i64, size: i64) -> Ring {
    vec![
        [x, y],
        [x + size, y],
        [x + size, y + size],
        [x, y + size],
        [x, y],
    ]
}

fn feature(code: &str, shape: Shape) -> (String, (Properties, Shape)) {
    (
        code.into(),
        (
            Properties {
                code: code.into(),
                name: code.into(),
                group: 113,
            },
            shape,
        ),
    )
}

#[test]
fn svg_preserves_multipart_geometry_and_holes() {
    let mut hole = square(2, 2, 2);
    hole.reverse();
    let shape = vec![vec![square(0, 0, 10), hole], vec![square(20, 20, 2)]];
    let map = Map {
        features: BTreeMap::from([feature("a", shape)]),
    };
    map.validate_polygons().unwrap();
    let region = map.bounds().unwrap();
    let rendered = map.runtime_geometry("a", region).unwrap();
    assert_eq!(
        rendered.svg_path,
        "M0 0.000022l0.00001 0 0 -0.00001 -0.00001 0zM0.000002 0.00002l0 -0.000002 0.000002 0 0 0.000002zM0.00002 0.000002l0.000002 0 0 -0.000002 -0.000002 0z"
    );
    assert_eq!(map.stats(), (2, 1, 12));
    assert_eq!(
        map.runtime_geometry("a", region).unwrap().svg_path,
        rendered.svg_path
    );
}

#[test]
fn topology_detects_a_lost_boundary_and_overlapping_municipalities() {
    let map = |x| Map {
        features: BTreeMap::from([
            feature("a", vec![vec![square(0, 0, 10)]]),
            feature("b", vec![vec![square(x, 0, 10)]]),
        ]),
    };
    let adjacent = map(10);
    adjacent.validate_polygons().unwrap();
    assert_eq!(adjacent.compare_topology(&adjacent).unwrap().len(), 1);
    assert!(map(11).compare_topology(&adjacent).is_err());
    assert!(map(9).validate_polygons().is_err());
}

#[test]
fn rejects_broken_rings() {
    assert!(normalize_ring(&[[0., 0.], [1., 1.], [2., 0.], [3., 1.]]).is_err());
    assert!(normalize_ring(&[[0., 0.], [f64::NAN, 1.], [2., 0.], [0., 0.]]).is_err());
    assert!(normalize_ring(&[[0., 0.], [0., 0.], [2., 0.], [0., 0.]]).is_err());
    let bow_tie = vec![[0, 0], [10, 10], [0, 10], [10, 0], [0, 0]];
    let map = Map {
        features: BTreeMap::from([feature("a", vec![vec![bow_tie]])]),
    };
    assert!(map.validate_polygons().is_err());
}

#[test]
fn shared_edges_include_enclaves_and_exclude_point_contacts() {
    let mut hole = square(2, 2, 3);
    hole.reverse();
    let map = Map {
        features: BTreeMap::from([
            feature(
                "outer",
                vec![vec![square(0, 0, 10), hole], vec![square(30, 30, 2)]],
            ),
            feature("enclave", vec![vec![square(2, 2, 3)]]),
            feature("corner", vec![vec![square(10, 10, 3)]]),
            feature("remote", vec![vec![square(40, 40, 4)]]),
        ]),
    };
    map.validate_polygons().unwrap();
    assert_eq!(
        map.neighbours().unwrap(),
        BTreeSet::from([("enclave", "outer")])
    );
}
