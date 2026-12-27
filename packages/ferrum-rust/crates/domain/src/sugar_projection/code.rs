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
    /// The requested closure falls outside the four- through seven-carbon profile.
    #[error(
        "the requested ring needs a four- through seven-carbon sugar with a reachable closing hydroxyl"
    )]
    RingCapacity,
    /// Ferrum's side-chain layout only supports hydroxylated tail stereocenters.
    #[error("a deoxy position after the ring closure is not supported")]
    TailDeoxy,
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
/// The profile supports four- through seven-carbon aldoses and 2-ketoses.
/// The C1 arm of a ketose precedes the ring. Every carbon after the ring
/// closure is retained, including configured heptose tails.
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
    if !(closure..=7).contains(&code.len()) {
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
    let anomer_reference_down = anomer_reference_down(code, ketose, d_series)?;
    atoms[1] = configured(
        &carbon,
        anomer_reference_down == (anomer == AnomerV1::Alpha),
    );
    add(&mut atoms, 1, oxygen.clone());
    if ketose {
        let first = add(&mut atoms, 1, carbon.clone());
        add(&mut atoms, first, oxygen.clone());
    }
    let ring_first_carbon = 1 + usize::from(ketose);
    let closing_ring_atom = closure - ring_first_carbon + 1;
    for source_carbon in (ring_first_carbon + 1)..closure {
        let Some(down) = fischer_down(code, source_carbon)? else {
            continue;
        };
        let ring_atom = source_carbon - ring_first_carbon + 1;
        atoms[ring_atom] = configured(&carbon, down);
        add(&mut atoms, ring_atom, oxygen.clone());
    }
    if code.len() > closure {
        let closing_down = fischer_down(code, closure)?.ok_or(SugarCodeErrorV1::RingCapacity)?;
        // Ring bonds are previous, next, tail, H. Replacing Fischer OH with
        // the tail reverses the configured order at the closing carbon.
        atoms[closing_ring_atom] = configured(&carbon, !closing_down);
        let mut parent = closing_ring_atom;
        for source_carbon in (closure + 1)..=code.len() {
            let tail = add(&mut atoms, parent, carbon.clone());
            if source_carbon == code.len() {
                add(&mut atoms, tail, oxygen.clone());
            } else {
                let down = fischer_down(code, source_carbon)?.ok_or(SugarCodeErrorV1::TailDeoxy)?;
                // Tail bonds are parent, OH, next, H. This order is the
                // opposite parity of a ring's previous, next, OH, H order.
                atoms[tail] = configured(&carbon, !down);
                add(&mut atoms, tail, oxygen.clone());
            }
            parent = tail;
        }
    }
    Ok(MolGraph::new(atoms, bonds, None)?)
}

fn anomer_reference_down(
    code: &str,
    ketose: bool,
    d_series: bool,
) -> Result<bool, SugarCodeErrorV1> {
    if !ketose && code.len() == 7 {
        return Ok(fischer_down(code, 5)?.unwrap_or(d_series));
    }
    Ok(d_series)
}

fn fischer_down(code: &str, source_carbon: usize) -> Result<Option<bool>, SugarCodeErrorV1> {
    let token = *code
        .as_bytes()
        .get(source_carbon - 1)
        .ok_or(SugarCodeErrorV1::InvalidChain)?;
    match token {
        b'R' | b'D' => Ok(Some(true)),
        b'L' => Ok(Some(false)),
        b'd' => Ok(None),
        _ => Err(SugarCodeErrorV1::InvalidChain),
    }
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
    use crate::sugar_projection::{clockwise, cyclic, neighbors};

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
        for code in ["ARDM", "MKLDM", "ARRRRRDM"] {
            assert!(matches!(
                sugar_code_graph_v1(code, RingForm::Pyranose, AnomerV1::Alpha),
                Err(SugarCodeErrorV1::RingCapacity)
            ));
        }
    }

    #[test]
    fn aldoheptose_pyranose_retains_every_tail_carbon_and_fischer_center() {
        let graph = sugar_code_graph_v1("ARLLRDM", RingForm::Pyranose, AnomerV1::Beta)
            .expect("D-glycero-D-galacto-heptose");
        assert_eq!(graph.atoms().len(), 14);
        // C5 closes the ring, so its former OH is replaced by the C6 tail.
        assert!(!clockwise(&graph, 5, [Some(4), Some(0), Some(10), None]).unwrap());
        // C6 has native ligand order parent, OH, next, H. Its D (= R) Fischer
        // configuration must therefore be counterclockwise in graph order.
        assert!(!clockwise(&graph, 10, [Some(5), Some(11), Some(12), None]).unwrap());
        assert_eq!(neighbors(&graph, 12).unwrap(), [10, 13]);
    }

    #[test]
    fn aldoheptose_uses_c5_not_terminal_series_for_anomeric_reference() {
        let alpha = sugar_code_graph_v1("ALLLLDM", RingForm::Furanose, AnomerV1::Alpha)
            .expect("mixed-prefix aldoheptofuranose");
        let beta = sugar_code_graph_v1("ALLLLDM", RingForm::Furanose, AnomerV1::Beta)
            .expect("mixed-prefix aldoheptofuranose");
        assert!(!clockwise(&alpha, 1, [Some(0), Some(2), Some(5), None]).unwrap());
        assert!(clockwise(&beta, 1, [Some(0), Some(2), Some(5), None]).unwrap());
    }

    #[test]
    fn ketoheptose_furanose_keeps_c1_arm_and_configures_c6_tail() {
        let graph = sugar_code_graph_v1("MKRRRDM", RingForm::Furanose, AnomerV1::Alpha)
            .expect("D-glycero-D-altro-2-heptulose");
        assert_eq!(graph.atoms().len(), 14);
        assert_eq!(neighbors(&graph, 6).unwrap(), [1, 7]);
        // C6 is D (= R) and is stored parent, OH, next, H in the C5 tail.
        assert!(!clockwise(&graph, 10, [Some(4), Some(11), Some(12), None]).unwrap());
        assert_eq!(neighbors(&graph, 12).unwrap(), [10, 13]);
    }

    #[test]
    fn ketoheptose_pyranose_keeps_the_c1_arm_and_terminal_c7() {
        let graph = sugar_code_graph_v1("MKLRRDM", RingForm::Pyranose, AnomerV1::Alpha)
            .expect("D-altro-2-heptulose");
        assert_eq!(graph.atoms().len(), 14);
        assert_eq!(neighbors(&graph, 7).unwrap(), [1, 8]);
        assert!(!clockwise(&graph, 5, [Some(4), Some(0), Some(12), None]).unwrap());
        assert_eq!(neighbors(&graph, 12).unwrap(), [5, 13]);
    }

    #[test]
    fn terminal_closure_has_one_penultimate_hydroxyl_branch() {
        let graph = sugar_code_graph_v1("ALRDM", RingForm::Pyranose, AnomerV1::Alpha)
            .expect("an aldopentopyranose");
        assert_eq!(graph.atoms().len(), 10);
        assert_eq!(neighbors(&graph, 4).unwrap(), [3, 5, 9]);
        assert_eq!(neighbors(&graph, 5).unwrap(), [4, 0]);
        cyclic::haworth(&graph).expect("terminal closure projects");
    }

    #[test]
    fn deoxy_positions_after_the_closure_are_explicitly_refused() {
        assert!(matches!(
            sugar_code_graph_v1("ARRRdDM", RingForm::Furanose, AnomerV1::Beta),
            Err(SugarCodeErrorV1::TailDeoxy)
        ));
    }

    #[test]
    fn deoxy_ring_positions_remain_supported_for_heptoses() {
        let graph = sugar_code_graph_v1("ARdRRDM", RingForm::Furanose, AnomerV1::Beta)
            .expect("a deoxy aldoheptofuranose with a valid C4 closure");
        assert_eq!(neighbors(&graph, 3).unwrap(), [2, 4]);
    }
}
