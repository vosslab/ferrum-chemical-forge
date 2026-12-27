//! The catalog's four authored D-glucose layouts use a common configured graph.

use ferrum_chemistry::MolGraph;

use crate::haworth::{HAWORTH_ARM, HAWORTH_BOND, RingForm, ring_template};
use crate::sugar_projection::{
    AnomerV1, Layout, SideChainWedge, SugarCodeErrorV1, sugar_code_graph_v1,
};

/// The four supported, named D-glucose Haworth drawings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StandaloneDGlucoseHaworthRecipeV1 {
    /// Alpha anomer drawn with a six-membered ring.
    AlphaDGlucopyranose,
    /// Beta anomer drawn with a six-membered ring.
    BetaDGlucopyranose,
    /// Alpha anomer drawn with a five-membered ring.
    AlphaDGlucofuranose,
    /// Beta anomer drawn with a five-membered ring.
    BetaDGlucofuranose,
}

impl StandaloneDGlucoseHaworthRecipeV1 {
    /// Return the same configured glucose graph as the sugar-code API, with
    /// the catalog's fixed side-chain positions and directed furanose wedge.
    ///
    /// # Errors
    ///
    /// Returns the sugar-code error if the glucose graph cannot be built.
    pub fn projection(self) -> Result<(MolGraph, Layout), SugarCodeErrorV1> {
        let (form, anomer) = match self {
            Self::AlphaDGlucopyranose => (RingForm::Pyranose, AnomerV1::Alpha),
            Self::BetaDGlucopyranose => (RingForm::Pyranose, AnomerV1::Beta),
            Self::AlphaDGlucofuranose => (RingForm::Furanose, AnomerV1::Alpha),
            Self::BetaDGlucofuranose => (RingForm::Furanose, AnomerV1::Beta),
        };
        let graph = sugar_code_graph_v1("ARLRDM", form, anomer)?;
        // Ring O, then the Fischer carbons in order. The furanose tail
        // places C5-OH to the left and the receding C5-C6 bond to the right.
        let mut points: Vec<_> = ring_template(form)
            .iter()
            .map(|[x, y]| [x * HAWORTH_BOND, y * HAWORTH_BOND])
            .collect();
        let mut wedges = Vec::new();
        let (c6, remaining_oh) = match form {
            RingForm::Pyranose => (
                [points[5][0], points[5][1] - HAWORTH_ARM],
                [points[4][0], points[4][1] + HAWORTH_ARM],
            ),
            RingForm::Furanose => {
                let c5 = [points[4][0], points[4][1] - HAWORTH_BOND];
                points.push(c5);
                wedges.push(SideChainWedge {
                    center: 5,
                    ligand: 6,
                    toward: false,
                });
                let y = c5[1] - HAWORTH_ARM / 2.0;
                ([c5[0] + HAWORTH_ARM, y], [c5[0] - HAWORTH_ARM, y])
            }
        };
        // O1, O2, O3, O4 (or O5) and O6 follow C6.
        let c1_offset = if anomer == AnomerV1::Beta {
            -HAWORTH_ARM
        } else {
            HAWORTH_ARM
        };
        points.extend([
            c6,
            [points[1][0], points[1][1] + c1_offset],
            [points[2][0], points[2][1] + HAWORTH_ARM],
            [points[3][0], points[3][1] - HAWORTH_ARM],
            remaining_oh,
            [c6[0] + 23.0, c6[1]],
        ]);
        let layout = Layout {
            points,
            rings: vec![(0..form.vertex_count()).collect()],
            wedges,
            hydrogens: Vec::new(),
        };
        Ok((graph, layout))
    }
}
