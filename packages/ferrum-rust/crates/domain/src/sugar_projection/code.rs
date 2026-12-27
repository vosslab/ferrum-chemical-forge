//! Build a cyclic sugar graph from the backbone positions of an OASA sugar code.

use crate::haworth::RingForm;
use ferrum_chemistry::{
    AtomChirality, AtomicNumber, BondOrder, MolAtom, MolBond, MolGraph, MolGraphError,
};
use thiserror::Error;

/// Configuration at the new stereocenter created by ring closure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnomerV1 {
    /// The anomeric hydroxyl is down in the conventional D-series projection.
    Alpha,
    /// The anomeric hydroxyl is up in the conventional D-series projection.
    Beta,
}

/// A sugar-code request that cannot produce a configured cyclic graph.
#[derive(Debug, Error)]
pub enum SugarCodeErrorV1 {
    /// The chain must identify a carbonyl, its Fischer centers and a terminal alcohol.
    #[error("expected an A or MK sugar code with R, L or d positions ending in DM or LM")]
    InvalidChain,
    /// The requested closure would need a missing carbon or a longer side chain.
    #[error("the requested ring must close at the last or penultimate carbon of this sugar")]
    RingCapacity,
    /// A graph invariant failed during construction.
    #[error(transparent)]
    Graph(#[from] MolGraphError),
}

/// Cyclize an aldose or 2-ketose using its Fischer code, ring form and anomer.
///
/// Each character describes one backbone carbon. For example, `ALRLM` is
/// L-xylose. A lowercase `d` removes the hydroxyl at an interior position.
/// The cyclic graph has ring oxygen first, then the anomeric carbon.
///
/// # Errors
///
/// Rejects unsupported codes and closures with more than one carbon after
/// the closing carbon. The C1 arm of a ketose precedes the ring.
pub fn sugar_code_graph_v1(
    code: &str,
    form: RingForm,
    anomer: AnomerV1,
) -> Result<MolGraph, SugarCodeErrorV1> {
    let (ketose, interior, series) = match code.as_bytes() {
        [b'A', interior @ .., series @ (b'D' | b'L'), b'M'] => (false, interior, *series),
        [b'M', b'K', interior @ .., series @ (b'D' | b'L'), b'M'] => (true, interior, *series),
        _ => return Err(SugarCodeErrorV1::InvalidChain),
    };
    if !interior
        .iter()
        .all(|token| matches!(token, b'R' | b'L' | b'd'))
    {
        return Err(SugarCodeErrorV1::InvalidChain);
    }
    let size = form.vertex_count();
    let closure = size - 1 + usize::from(ketose);
    if !(closure..=closure + 1).contains(&code.len()) {
        return Err(SugarCodeErrorV1::RingCapacity);
    }
    let carbon = MolAtom::new(AtomicNumber::try_from(6)?, None, None, None, false)?;
    let oxygen = MolAtom::new(AtomicNumber::try_from(8)?, None, None, None, false)?;
    let mut atoms = vec![carbon.clone(); size];
    atoms[0] = oxygen.clone();
    // Insert every ring bond before any branches. Each carbon's reference
    // ligand order is then previous, next, substituent, H (or the C1 arm).
    let mut bonds: Vec<_> = (0..size)
        .map(|index| MolBond::new(index, (index + 1) % size, BondOrder::Single, false))
        .collect();
    let mut add = |atoms: &mut Vec<MolAtom>, parent, atom| {
        let index = atoms.len();
        atoms.push(atom);
        bonds.push(MolBond::new(parent, index, BondOrder::Single, false));
        index
    };
    let d_series = series == b'D';
    atoms[1] = configured(&carbon, d_series == (anomer == AnomerV1::Alpha));
    add(&mut atoms, 1, oxygen.clone());
    if ketose {
        let first = add(&mut atoms, 1, carbon.clone());
        add(&mut atoms, first, oxygen.clone());
    }
    for (index, token) in interior.iter().enumerate() {
        if *token != b'd' {
            atoms[index + 2] = configured(&carbon, *token == b'R');
            add(&mut atoms, index + 2, oxygen.clone());
        }
    }
    // A terminal closure leaves the penultimate OH on the ring. Otherwise
    // that OH supplies the ring oxygen and the remaining CH2OH faces away.
    let penultimate = interior.len() + 2;
    if code.len() == closure {
        atoms[penultimate] = configured(&carbon, d_series);
        add(&mut atoms, penultimate, oxygen);
    } else {
        atoms[penultimate] = configured(&carbon, !d_series);
        let last = add(&mut atoms, penultimate, carbon);
        add(&mut atoms, last, oxygen);
    }
    Ok(MolGraph::new(atoms, bonds, None)?)
}

fn configured(carbon: &MolAtom, down: bool) -> MolAtom {
    carbon.clone().with_chirality(if down {
        AtomChirality::TetrahedralCw
    } else {
        AtomChirality::TetrahedralCcw
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sugar_projection::{cyclic, neighbors};

    #[test]
    fn deoxyribose_lacks_the_c2_oxygen_and_keeps_the_beta_face() {
        let graph = sugar_code_graph_v1("AdRDM", RingForm::Furanose, AnomerV1::Beta)
            .expect("2-deoxy-D-ribose");
        let layout = cyclic::haworth(&graph).expect("projected sugar");
        assert_eq!(graph.atoms().len(), 9);
        assert_eq!(neighbors(&graph, 2).unwrap().len(), 2);
        let oxygen = neighbors(&graph, 1).unwrap()[2];
        assert!(layout.points[oxygen][1] < layout.points[1][1]);
    }

    #[test]
    fn invalid_codes_and_impossible_closures_are_refused() {
        for code in ["", "ARDRDM", "ARLRDp", "A2LRDM", "AéDM", "ALRLM ", "MRKRDM"] {
            assert!(matches!(
                sugar_code_graph_v1(code, RingForm::Pyranose, AnomerV1::Alpha),
                Err(SugarCodeErrorV1::InvalidChain)
            ));
        }
        for code in ["ARDM", "MKLDM", "ARRRRDM"] {
            assert!(matches!(
                sugar_code_graph_v1(code, RingForm::Pyranose, AnomerV1::Alpha),
                Err(SugarCodeErrorV1::RingCapacity)
            ));
        }
    }
}
