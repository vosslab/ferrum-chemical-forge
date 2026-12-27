//! Deterministic graph-analysis behavior tests.

use std::collections::BTreeSet;

use crate::{
    Atom, Bond, Identifier, Molecule, NonAtomVertex, Position, RecordId, RecordKind, VertexRef,
};

fn source(value: &str) -> Identifier {
    Identifier::new(value).expect("test source ID is nonblank")
}

fn atom(index: usize) -> Atom {
    Atom::new(
        source(&format!("a{index}")),
        Some("C".to_owned()),
        Position::new(index as f64, 0.0, 0.0).expect("test position is finite"),
        None,
        None,
        None,
        None,
        None,
        None,
    )
    .expect("test atom is valid")
}

fn vertex(atom: &Atom) -> VertexRef {
    VertexRef::Atom(atom.identity().clone())
}

fn molecule(vertex_count: usize, edges: &[(usize, usize)]) -> Molecule {
    let atoms = (0..vertex_count).map(atom).collect::<Vec<_>>();
    let bonds = edges
        .iter()
        .enumerate()
        .map(|(index, &(start, end))| {
            Bond::new(
                source(&format!("b{index}")),
                vertex(&atoms[start]),
                vertex(&atoms[end]),
                None,
                None,
                None,
                None,
            )
            .expect("test bond is valid")
        })
        .collect();
    Molecule::new(
        source("m1"),
        None,
        atoms,
        Vec::new(),
        Vec::new(),
        Vec::new(),
        bonds,
    )
    .expect("test molecule is valid")
}

fn vertex_source_id(vertex: &VertexRef) -> &str {
    let identity = match vertex {
        VertexRef::Atom(identity)
        | VertexRef::Group(identity)
        | VertexRef::Text(identity)
        | VertexRef::Query(identity) => identity,
    };
    record_source_id(identity)
}

fn record_source_id(identity: &RecordId) -> &str {
    identity.source_id().as_str()
}

fn vertex_ids(vertices: &[VertexRef]) -> Vec<&str> {
    vertices.iter().map(vertex_source_id).collect()
}

fn bond_ids(bonds: &[RecordId]) -> Vec<&str> {
    bonds.iter().map(record_source_id).collect()
}

#[test]
fn graph_view_keeps_petgraph_indexes_private_and_all_vertex_kinds_connected() {
    let atoms = vec![atom(0)];
    let group = NonAtomVertex::new(RecordKind::Group, source("g1")).expect("group is valid");
    let query = NonAtomVertex::new(RecordKind::Query, source("q1")).expect("query is valid");
    let bonds = vec![
        Bond::new(
            source("b0"),
            vertex(&atoms[0]),
            VertexRef::Group(group.identity().clone()),
            None,
            None,
            None,
            None,
        )
        .expect("atom-group bond is valid"),
        Bond::new(
            source("b1"),
            VertexRef::Group(group.identity().clone()),
            VertexRef::Query(query.identity().clone()),
            None,
            None,
            None,
            None,
        )
        .expect("group-query bond is valid"),
    ];
    let molecule = Molecule::new(
        source("mixed"),
        None,
        atoms,
        vec![group],
        Vec::new(),
        vec![query],
        bonds,
    )
    .expect("mixed molecule is valid");
    let graph = molecule.graph();

    assert_eq!(graph.vertex_count(), 3);
    assert_eq!(graph.bond_count(), 2);
    assert_eq!(
        vertex_ids(graph.connected_components()[0].vertices()),
        ["a0", "g1", "q1"]
    );
}

#[test]
fn components_and_connectivity_have_stable_source_order() {
    let molecule = molecule(5, &[(0, 2), (2, 4), (1, 3)]);
    let graph = molecule.graph();
    let components = graph.connected_components();

    assert!(!graph.is_connected());
    assert_eq!(components.len(), 2);
    assert_eq!(vertex_ids(components[0].vertices()), ["a0", "a2", "a4"]);
    assert_eq!(vertex_ids(components[1].vertices()), ["a1", "a3"]);
    assert!(
        graph
            .has_path(&vertex(&molecule.atoms()[0]), &vertex(&molecule.atoms()[4]))
            .expect("both vertices exist")
    );
    assert!(
        !graph
            .has_path(&vertex(&molecule.atoms()[0]), &vertex(&molecule.atoms()[1]))
            .expect("both vertices exist")
    );
}

#[test]
fn unknown_vertex_queries_return_an_owned_typed_error() {
    let molecule = molecule(2, &[(0, 1)]);
    let graph = molecule.graph();
    let missing = vertex(&atom(99));
    let error = graph
        .has_path(&vertex(&molecule.atoms()[0]), &missing)
        .expect_err("foreign vertex is rejected");

    assert_eq!(error.vertex, missing);
}

#[test]
fn bridges_and_articulation_points_return_ferrum_identities_in_stable_order() {
    let molecule = molecule(5, &[(0, 1), (1, 2), (2, 0), (2, 3), (3, 4)]);
    let graph = molecule.graph();

    assert_eq!(bond_ids(&graph.bridges()), ["b3", "b4"]);
    assert_eq!(vertex_ids(&graph.articulation_points()), ["a2", "a3"]);
}

#[test]
fn dijkstra_distances_and_tie_broken_shortest_path_are_deterministic() {
    let molecule = molecule(5, &[(0, 1), (0, 2), (1, 3), (2, 3)]);
    let graph = molecule.graph();
    let source = vertex(&molecule.atoms()[0]);
    let target = vertex(&molecule.atoms()[3]);
    let distances = graph.distances_from(&source).expect("source vertex exists");

    assert_eq!(
        distances
            .iter()
            .map(|entry| (vertex_source_id(entry.vertex()), entry.distance()))
            .collect::<Vec<_>>(),
        [("a0", 0), ("a1", 1), ("a2", 1), ("a3", 2)]
    );
    assert_eq!(
        vertex_ids(
            &graph
                .shortest_path(&source, &target)
                .expect("query vertices exist")
                .expect("target is reachable")
        ),
        ["a0", "a1", "a3"]
    );
}

#[test]
fn floyd_warshall_marks_disconnected_pairs_without_magic_distances() {
    let molecule = molecule(4, &[(0, 1), (2, 3)]);
    let graph = molecule.graph();
    let distances = graph.all_pairs_distances();

    assert_eq!(
        distances
            .distance(&vertex(&molecule.atoms()[0]), &vertex(&molecule.atoms()[1]))
            .expect("vertices exist"),
        Some(1)
    );
    assert_eq!(
        distances
            .distance(&vertex(&molecule.atoms()[0]), &vertex(&molecule.atoms()[2]))
            .expect("vertices exist"),
        None
    );
    assert_eq!(graph.diameter(), 1);
}

#[test]
fn maximum_matching_is_maximal_in_cardinality_and_repeatable() {
    let molecule = molecule(5, &[(0, 1), (1, 2), (2, 3), (3, 4)]);
    let graph = molecule.graph();
    let expected = graph.maximum_matching();

    assert_eq!(expected.len(), 2);
    let matched = expected
        .iter()
        .flat_map(|pair| {
            [
                vertex_source_id(pair.first()),
                vertex_source_id(pair.second()),
            ]
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(matched.len(), 4);
    for _ in 0..100 {
        assert_eq!(graph.maximum_matching(), expected);
    }
}

#[test]
fn shortest_stable_bfs_forest_defines_exact_fundamental_cycles() {
    let molecule = molecule(4, &[(0, 1), (1, 2), (2, 3), (3, 0), (0, 2)]);
    let graph = molecule.graph();
    let basis = graph.cycle_basis();

    assert_eq!(graph.cycle_rank(), 2);
    assert_eq!(basis.len(), graph.cycle_rank());
    assert_eq!(vertex_ids(basis[0].vertices()), ["a0", "a1", "a2"]);
    assert_eq!(bond_ids(basis[0].bonds()), ["b0", "b1", "b4"]);
    assert_eq!(vertex_ids(basis[1].vertices()), ["a0", "a2", "a3"]);
    assert_eq!(bond_ids(basis[1].bonds()), ["b4", "b2", "b3"]);
    for _ in 0..100 {
        assert_eq!(graph.cycle_basis(), basis);
    }
}

#[test]
fn disconnected_and_parallel_edge_cycles_have_the_correct_cycle_rank() {
    let disconnected = molecule(6, &[(0, 1), (1, 2), (2, 0), (3, 4), (4, 5), (5, 3)]);
    let disconnected_graph = disconnected.graph();
    assert_eq!(disconnected_graph.cycle_rank(), 2);
    assert_eq!(disconnected_graph.cycle_basis().len(), 2);

    let parallel = molecule(2, &[(0, 1), (0, 1)]);
    let parallel_basis = parallel.graph().cycle_basis();
    assert_eq!(parallel_basis.len(), 1);
    assert_eq!(vertex_ids(parallel_basis[0].vertices()), ["a0", "a1"]);
    assert_eq!(bond_ids(parallel_basis[0].bonds()), ["b0", "b1"]);
}

#[test]
fn empty_and_single_vertex_graphs_use_mathematical_boundary_values() {
    let empty = molecule(0, &[]);
    let empty_graph = empty.graph();
    assert!(empty_graph.is_connected());
    assert_eq!(empty_graph.cycle_rank(), 0);
    assert_eq!(empty_graph.diameter(), 0);

    let single = molecule(1, &[]);
    let single_graph = single.graph();
    assert!(single_graph.is_connected());
    assert_eq!(single_graph.connected_components().len(), 1);
    assert_eq!(single_graph.cycle_rank(), 0);
    assert_eq!(single_graph.diameter(), 0);
}
