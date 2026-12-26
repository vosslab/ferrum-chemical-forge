//! Pure lowering of projected molecule facts to native chemistry graphs.
//!
//! Use [`lower_direct_molecule_graph`] to produce an owned graph from authored
//! atom and bond facts. [`lower_direct_molecule_graph_with_validated_atom`]
//! also lets an adapter observe validated atom positions as lowering proceeds.

mod direct_molecule_graph;

pub use direct_molecule_graph::{
    LoweredMoleculeGraph, MoleculeGraphLoweringError, MoleculeGraphLoweringWithAtomError,
    lower_direct_molecule_graph, lower_direct_molecule_graph_with_validated_atom,
};
