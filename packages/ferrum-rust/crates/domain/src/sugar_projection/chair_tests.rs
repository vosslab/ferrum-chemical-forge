use ferrum_chemistry::{AtomChirality, AtomicNumber, BondOrder, MolAtom, MolBond, MolGraph};

use super::{chair, chair_points, external_neighbors};

fn atom(number: u8, chirality: AtomChirality) -> MolAtom {
    MolAtom::new(
        AtomicNumber::try_from(number).unwrap(),
        None,
        None,
        None,
        false,
    )
    .unwrap()
    .with_chirality(chirality)
}

fn bond(first: usize, second: usize) -> MolBond {
    MolBond::new(first, second, BondOrder::Single, false)
}

fn glucose(c1: AtomChirality) -> MolGraph {
    let cw = AtomChirality::TetrahedralCw;
    let ccw = AtomChirality::TetrahedralCcw;
    MolGraph::new(
        vec![
            atom(8, AtomChirality::Unspecified),
            atom(6, c1),
            atom(6, cw),
            atom(6, ccw),
            atom(6, cw),
            atom(6, ccw),
            atom(8, AtomChirality::Unspecified),
            atom(8, AtomChirality::Unspecified),
            atom(8, AtomChirality::Unspecified),
            atom(8, AtomChirality::Unspecified),
            atom(6, AtomChirality::Unspecified),
        ],
        vec![
            bond(0, 1),
            bond(1, 2),
            bond(2, 3),
            bond(3, 4),
            bond(4, 5),
            bond(5, 0),
            bond(1, 6),
            bond(2, 7),
            bond(3, 8),
            bond(4, 9),
            bond(5, 10),
        ],
        None,
    )
    .unwrap()
}

#[test]
fn beta_glucose_places_every_nonhydrogen_ring_substituent_equatorial() {
    let graph = glucose(AtomChirality::TetrahedralCcw);
    let mut atoms = graph.atoms().to_vec();
    let deuterium = atoms.len();
    atoms.push(
        MolAtom::new(
            AtomicNumber::try_from(1).unwrap(),
            None,
            Some(2),
            None,
            false,
        )
        .unwrap(),
    );
    let mut bonds = graph.bonds().to_vec();
    bonds.push(bond(6, deuterium));
    let graph = MolGraph::new(atoms, bonds, None).unwrap();
    let layout = chair(&graph).unwrap();
    for bond in graph.bonds() {
        let [x1, y1] = layout.points[bond.start()];
        let [x2, y2] = layout.points[bond.end()];
        let expected = if bond.end() == deuterium { 18.0 } else { 24.0 };
        let length = (x2 - x1).hypot(y2 - y1);
        assert!(
            (length - expected).abs() < 1e-10,
            "bond {} to {} measures {length} pt, expected {expected}",
            bond.start(),
            bond.end(),
        );
    }
    let vertices = chair_points();
    for (position, attachment) in (1..=5).zip(6..=10) {
        let center = vertices[position];
        let placed = layout.points[attachment];
        assert_ne!(
            placed[0], center[0],
            "C{position} beta substituent is axial"
        );
    }
    assert!(layout.points[6][0] > vertices[1][0]);
    assert!(layout.points[6][1] < vertices[1][1]);
    assert!(layout.points[7][0] > vertices[2][0]);
    assert!(layout.points[7][1] > vertices[2][1]);
    assert!(layout.points[8][0] < vertices[3][0]);
    assert!(layout.points[8][1] < vertices[3][1]);
    assert!(layout.points[9][0] < vertices[4][0]);
    assert!(layout.points[9][1] > vertices[4][1]);
    assert!(layout.points[10][0] > vertices[5][0]);
    assert!(layout.points[10][1] < vertices[5][1]);
    assert!(layout.hydrogens.is_empty());
    assert!(layout.rings.is_empty());
}

#[test]
fn alpha_glucose_places_the_anomeric_substituent_axially() {
    let layout = chair(&glucose(AtomChirality::TetrahedralCw)).unwrap();
    let c1 = chair_points()[1];
    assert_eq!(layout.points[6][0], c1[0]);
    assert!(layout.points[6][1] > c1[1]);
}

#[test]
#[ignore = "requires FERRUM_SUGAR_PROJECTION_ADAPTER naming a sealed native adapter"]
fn native_glucose_configuration_receipt() {
    use std::path::Path;

    use ferrum_chemistry::NativeChemEngine;

    let adapter = std::env::var("FERRUM_SUGAR_PROJECTION_ADAPTER")
        .expect("set FERRUM_SUGAR_PROJECTION_ADAPTER to a sealed adapter");
    let engine = NativeChemEngine::load(Path::new(&adapter)).expect("native adapter loads");
    for source in [
        "OC[C@H]1O[C@H](O)[C@H](O)[C@@H](O)[C@@H]1O",
        "OC[C@H]1O[C@@H](O)[C@H](O)[C@@H](O)[C@@H]1O",
    ] {
        let graph = engine
            .smiles_to_molecule(source)
            .expect("configured glucose parses");
        let ring = super::pyranose_ring(graph.molecule()).expect("pyranose ring resolves");
        let configuration = (1..6)
            .map(|position| {
                let external = external_neighbors(graph.molecule(), ring[position], &ring)
                    .expect("ring neighbors resolve");
                super::clockwise(
                    graph.molecule(),
                    ring[position],
                    [
                        Some(ring[(position + 5) % 6]),
                        Some(ring[(position + 1) % 6]),
                        Some(external[0]),
                        None,
                    ],
                )
                .expect("configured ring center resolves")
            })
            .collect::<Vec<_>>();
        let expected = if source == "OC[C@H]1O[C@@H](O)[C@H](O)[C@@H](O)[C@@H]1O" {
            [false, true, false, true, false]
        } else {
            [true, true, false, true, false]
        };
        assert_eq!(configuration, expected);
        let layout = chair(graph.molecule()).expect("configured glucose chair projects");
        assert!(layout.hydrogens.is_empty());
        for first in 0..layout.points.len() {
            for second in first + 1..layout.points.len() {
                assert_ne!(layout.points[first], layout.points[second]);
            }
        }
        let c1 = ring[1];
        let oxygen =
            external_neighbors(graph.molecule(), c1, &ring).expect("anomeric neighbors resolve")[0];
        let c1_point = layout.points[c1];
        if expected[0] {
            assert_eq!(layout.points[oxygen][0], c1_point[0]);
        } else {
            assert_ne!(layout.points[oxygen][0], c1_point[0]);
        }
    }
}
