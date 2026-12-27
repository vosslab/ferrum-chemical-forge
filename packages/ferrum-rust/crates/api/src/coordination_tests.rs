use super::{CoordinationAtomIndexV1, bounds, center, fit_factor};
use ferrum_document::{MoleculeInsertionAtomV1, Point3V1};
use ferrum_geometry::Point2;

fn atom(x: f64, y: f64) -> MoleculeInsertionAtomV1 {
    MoleculeInsertionAtomV1::new(
        "N",
        Point3V1::new(x, y, 0.0).expect("finite point"),
        None,
        None,
        None,
    )
    .expect("valid atom")
}

#[test]
fn donor_centroid_is_exact_and_does_not_depend_on_atom_order() {
    let atoms = vec![atom(-8.0, 2.0), atom(6.0, 10.0), atom(2.0, -4.0)];
    let center = center(
        &atoms,
        &[CoordinationAtomIndexV1(2), CoordinationAtomIndexV1(0)],
    );
    assert_eq!(center.x(), -3.0);
    assert_eq!(center.y(), -1.0);
    assert_eq!(center.z(), 0.0);
}

#[test]
fn page_fit_never_upscales_and_preserves_aspect_ratio() {
    assert_eq!(fit_factor(100.0, 20.0, 240.0, 60.0), 1.0);
    assert_eq!(fit_factor(400.0, 200.0, 200.0, 140.0), 0.5);
    assert_eq!(fit_factor(0.0, 400.0, 100.0, 100.0), 0.25);
}

#[test]
fn bounds_cover_every_native_point() {
    let points = [
        Point2::new(-4.0, 8.0).expect("finite"),
        Point2::new(12.0, -2.0).expect("finite"),
        Point2::new(3.0, 10.0).expect("finite"),
    ];
    assert_eq!(bounds(&points).expect("bounds"), (-4.0, 12.0, -2.0, 10.0));
}
