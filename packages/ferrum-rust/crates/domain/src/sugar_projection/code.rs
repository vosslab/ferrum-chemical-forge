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
/// The cyclic graph has ring oxygen first, then C1 through the last carbon,
/// then the hydroxyl oxygens in carbon order.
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
    let anomeric = if ketose { 2 } else { 1 };
    let closure = anomeric + form.vertex_count() - 2;
    if !(closure..=7).contains(&code.len()) {
        return Err(SugarCodeErrorV1::RingCapacity);
    }
    let carbon = MolAtom::new(AtomicNumber::try_from(6)?, None, None, None, false)?;
    let methine = MolAtom::new(carbon.atomic_number(), None, None, Some(1), false)?;
    let oxygen = MolAtom::new(AtomicNumber::try_from(8)?, None, None, None, false)?;
    // Index zero is the ring oxygen. Carbon indices match Fischer positions,
    // including side chains. Append the hydroxyl oxygens in the same order.
    let mut atoms = vec![carbon.clone(); code.len() + 1];
    atoms[0] = oxygen.clone();
    let single = |a, b| MolBond::new(a, b, BondOrder::Single, false);
    let mut bonds = vec![single(0, anomeric)];
    bonds.extend((anomeric..closure).map(|index| single(index, index + 1)));
    bonds.push(single(closure, 0));
    bonds.extend((closure..code.len()).map(|index| single(index, index + 1)));

    let reference = anomer_reference_down(code, ketose, series == b'D')?;
    atoms[anomeric] = configured(
        if ketose { &carbon } else { &methine },
        reference == (anomer == AnomerV1::Alpha),
    );
    // The backbone gives the same previous, next, OH, H reference order
    // inside and outside the ring. At closure, ring O takes the OH site
    // before the tail carbon, reversing those two ligands.
    for index in 1..=code.len() {
        if index > anomeric && index < code.len() {
            let Some(down) = fischer_down(code, index)? else {
                if index == closure {
                    return Err(SugarCodeErrorV1::RingCapacity);
                }
                if index > closure {
                    return Err(SugarCodeErrorV1::TailDeoxy);
                }
                continue;
            };
            atoms[index] = configured(&methine, if index == closure { !down } else { down });
        }
        if index != closure {
            bonds.push(single(index, atoms.len()));
            atoms.push(oxygen.clone());
        }
    }
    if ketose {
        // The C1 arm occupies the fourth ligand site at C2 instead of H.
        bonds.push(single(anomeric, 1));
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
        // Closing the ring consumes the C5 hydroxyl. Check C5 and the
        // remaining C6 Fischer center in previous, oxygen, next, H order.
        assert!(!clockwise(&graph, 5, [Some(4), Some(0), Some(6), None]).unwrap());
        assert!(!clockwise(&graph, 6, [Some(5), Some(12), Some(7), None]).unwrap());
        assert_eq!(neighbors(&graph, 7).unwrap(), [6, 13]);
    }

    #[test]
    fn aldoheptose_uses_c5_not_terminal_series_for_anomeric_reference() {
        let alpha = sugar_code_graph_v1("ALLLLDM", RingForm::Furanose, AnomerV1::Alpha)
            .expect("mixed-prefix aldoheptofuranose");
        let beta = sugar_code_graph_v1("ALLLLDM", RingForm::Furanose, AnomerV1::Beta)
            .expect("mixed-prefix aldoheptofuranose");
        assert!(!clockwise(&alpha, 1, [Some(0), Some(2), Some(8), None]).unwrap());
        assert!(clockwise(&beta, 1, [Some(0), Some(2), Some(8), None]).unwrap());
    }

    #[test]
    fn ketoheptose_furanose_keeps_c1_arm_and_configures_c6_tail() {
        let graph = sugar_code_graph_v1("MKRRRDM", RingForm::Furanose, AnomerV1::Alpha)
            .expect("configured ketoheptose");
        // C2 has both its hydroxyl and the C1 arm, with no hydrogen.
        assert!(clockwise(&graph, 2, [Some(0), Some(3), Some(9), Some(1)]).unwrap());
        assert!(!clockwise(&graph, 6, [Some(5), Some(12), Some(7), None]).unwrap());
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
