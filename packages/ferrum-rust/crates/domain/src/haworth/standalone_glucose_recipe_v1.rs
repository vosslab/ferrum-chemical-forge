//! Closed, source-owned native D-glucose Haworth recipes.
//!
//! These are drawing recipes, rather than a carbohydrate name parser.  They
//! intentionally describe only the four structures offered by the native tool.

use thiserror::Error;

use crate::haworth::{HAWORTH_ARM, HAWORTH_BOND, HaworthPoint, RingForm, ring_template};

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

/// One source-owned atom fact, retained in canonical recipe order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandaloneHaworthAtomV1 {
    role: &'static str,
    element: &'static str,
    local: HaworthPoint,
}
impl StandaloneHaworthAtomV1 {
    /// Return the recipe-local atom label, such as `C1` for the anomeric carbon.
    #[must_use]
    pub const fn role(self) -> &'static str {
        self.role
    }
    /// Return the canonical element symbol for this recipe atom.
    #[must_use]
    pub const fn element(self) -> &'static str {
        self.element
    }
    /// Return the position in drawing units before placement translation.
    #[must_use]
    pub const fn local(self) -> HaworthPoint {
        self.local
    }
}

/// Persisted presentation fact for one single chemical edge.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StandaloneHaworthBondTokenV1 {
    /// Ordinary single-bond presentation, persisted as `n1`.
    N1,
    /// Bold single-bond presentation, persisted as `q1`.
    Q1,
    /// Wedge single-bond presentation, persisted as `w1`.
    W1,
    /// Hashed stereobond directed away from the observer, persisted as `h1`.
    H1,
}
/// Front or back depth of a ring edge in the standalone depiction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StandaloneHaworthPositionV1 {
    /// Ring edge on the visually nearer side.
    Front,
    /// Ring edge on the visually farther side.
    Back,
}
/// One single bond between recipe atoms with its authored presentation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StandaloneHaworthBondV1 {
    start: usize,
    end: usize,
    token: StandaloneHaworthBondTokenV1,
    position: Option<StandaloneHaworthPositionV1>,
}
impl StandaloneHaworthBondV1 {
    /// Return the zero-based recipe atom index at the start of the bond.
    #[must_use]
    pub const fn start(self) -> usize {
        self.start
    }
    /// Return the zero-based recipe atom index at the end of the bond.
    #[must_use]
    pub const fn end(self) -> usize {
        self.end
    }
    /// Return the CDML presentation token for this edge.
    #[must_use]
    pub const fn token(self) -> StandaloneHaworthBondTokenV1 {
        self.token
    }
    /// Return the ring depth, or `None` for a bond outside the ring.
    #[must_use]
    pub const fn position(self) -> Option<StandaloneHaworthPositionV1> {
        self.position
    }
}

/// Return the canonical ring edges and front-face roles for a Haworth form.
///
/// The center front edge is `q1` from C2 to C3. Its neighboring shoulders
/// are directed `w1` edges C1 to C2 and C4 to C3. All remaining ring edges
/// are ordinary back edges.
#[must_use]
pub fn ring_bonds(ring_form: RingForm) -> Vec<StandaloneHaworthBondV1> {
    let count = ring_template(ring_form).len();
    (0..count)
        .map(|index| {
            let (start, end) = match index {
                3 => (4, 3),
                _ => (index, (index + 1) % count),
            };
            let (token, position) = match (start, end) {
                (2, 3) => (
                    StandaloneHaworthBondTokenV1::Q1,
                    Some(StandaloneHaworthPositionV1::Front),
                ),
                (1, 2) | (4, 3) => (
                    StandaloneHaworthBondTokenV1::W1,
                    Some(StandaloneHaworthPositionV1::Front),
                ),
                _ => (
                    StandaloneHaworthBondTokenV1::N1,
                    Some(StandaloneHaworthPositionV1::Back),
                ),
            };
            StandaloneHaworthBondV1 {
                start,
                end,
                token,
                position,
            }
        })
        .collect()
}

/// Immutable closed recipe receipt used by the document authoring boundary.
#[derive(Clone, Debug, PartialEq)]
pub struct StandaloneDGlucoseHaworthReceiptV1 {
    recipe: StandaloneDGlucoseHaworthRecipeV1,
    atoms: Vec<StandaloneHaworthAtomV1>,
    bonds: Vec<StandaloneHaworthBondV1>,
}
impl StandaloneDGlucoseHaworthReceiptV1 {
    /// Return the anomer and ring form that produced this receipt.
    #[must_use]
    pub const fn recipe(&self) -> StandaloneDGlucoseHaworthRecipeV1 {
        self.recipe
    }
    /// Borrow the canonical atom sequence addressed by the recipe bond indices.
    #[must_use]
    pub fn atoms(&self) -> &[StandaloneHaworthAtomV1] {
        &self.atoms
    }
    /// Borrow recipe bonds with their authored orientation and presentation.
    #[must_use]
    pub fn bonds(&self) -> &[StandaloneHaworthBondV1] {
        &self.bonds
    }
}

/// Failure to construct finite local geometry for a closed D-glucose recipe.
#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum StandaloneDGlucoseHaworthErrorV1 {
    /// One or more constructed drawing coordinates were not finite.
    #[error("standalone Haworth geometry must remain finite")]
    Geometry,
}

/// Build a normal-orientation D-glucose Haworth recipe from shared geometry.
///
/// # Errors
///
/// Returns [`StandaloneDGlucoseHaworthErrorV1::Geometry`] if any authored
/// coordinate fails the finite-geometry invariant.
pub fn standalone_d_glucose_haworth_recipe_v1(
    recipe: StandaloneDGlucoseHaworthRecipeV1,
) -> Result<StandaloneDGlucoseHaworthReceiptV1, StandaloneDGlucoseHaworthErrorV1> {
    let pyranose = matches!(
        recipe,
        StandaloneDGlucoseHaworthRecipeV1::AlphaDGlucopyranose
            | StandaloneDGlucoseHaworthRecipeV1::BetaDGlucopyranose
    );
    let beta = matches!(
        recipe,
        StandaloneDGlucoseHaworthRecipeV1::BetaDGlucopyranose
            | StandaloneDGlucoseHaworthRecipeV1::BetaDGlucofuranose
    );
    let point = |x, y| HaworthPoint { x, y };
    let ring_form = if pyranose {
        RingForm::Pyranose
    } else {
        RingForm::Furanose
    };
    let template = ring_template(ring_form);
    let ring_point = |index: usize| {
        let [x, y] = template[index];
        point(x * HAWORTH_BOND, y * HAWORTH_BOND)
    };
    let atoms = if pyranose {
        let c5 = ring_point(5);
        let c6 = point(c5.x, c5.y - HAWORTH_ARM);
        vec![
            atom("O5", "O", ring_point(0)),
            atom("C1", "C", ring_point(1)),
            atom("C2", "C", ring_point(2)),
            atom("C3", "C", ring_point(3)),
            atom("C4", "C", ring_point(4)),
            atom("C5", "C", c5),
            atom("C6", "C", c6),
            atom(
                "O1",
                "O",
                if beta {
                    point(ring_point(1).x, ring_point(1).y - HAWORTH_ARM)
                } else {
                    point(ring_point(1).x, ring_point(1).y + HAWORTH_ARM)
                },
            ),
            atom(
                "O2",
                "O",
                point(ring_point(2).x, ring_point(2).y + HAWORTH_ARM),
            ),
            atom(
                "O3",
                "O",
                point(ring_point(3).x, ring_point(3).y - HAWORTH_ARM),
            ),
            atom(
                "O4",
                "O",
                point(ring_point(4).x, ring_point(4).y + HAWORTH_ARM),
            ),
            atom("O6", "O", point(c6.x + 23.0, c6.y)),
        ]
    } else {
        let c4 = ring_point(4);
        // The exocyclic C5 stereocenter has OH to the left and its
        // hydroxymethyl group receding to the right.
        let c5 = point(c4.x, c4.y - HAWORTH_BOND);
        let c6 = point(c5.x + HAWORTH_ARM, c5.y - HAWORTH_ARM / 2.0);
        vec![
            atom("O4", "O", ring_point(0)),
            atom("C1", "C", ring_point(1)),
            atom("C2", "C", ring_point(2)),
            atom("C3", "C", ring_point(3)),
            atom("C4", "C", c4),
            atom("C5", "C", c5),
            atom("C6", "C", c6),
            atom(
                "O1",
                "O",
                point(
                    ring_point(1).x,
                    ring_point(1).y + if beta { -HAWORTH_ARM } else { HAWORTH_ARM },
                ),
            ),
            atom(
                "O2",
                "O",
                point(ring_point(2).x, ring_point(2).y + HAWORTH_ARM),
            ),
            atom(
                "O3",
                "O",
                point(ring_point(3).x, ring_point(3).y - HAWORTH_ARM),
            ),
            atom(
                "O5",
                "O",
                point(c5.x - HAWORTH_ARM, c5.y - HAWORTH_ARM / 2.0),
            ),
            atom("O6", "O", point(c6.x + 23.0, c6.y)),
        ]
    };
    if atoms
        .iter()
        .any(|fact| !fact.local.x.is_finite() || !fact.local.y.is_finite())
    {
        return Err(StandaloneDGlucoseHaworthErrorV1::Geometry);
    }
    let mut bonds = ring_bonds(ring_form);
    if pyranose {
        bonds.extend([
            edge(5, 6),
            edge(1, 7),
            edge(2, 8),
            edge(3, 9),
            edge(4, 10),
            edge(6, 11),
        ]);
    } else {
        bonds.extend([
            edge(4, 5),
            StandaloneHaworthBondV1 {
                token: StandaloneHaworthBondTokenV1::H1,
                ..edge(5, 6)
            },
            edge(1, 7),
            edge(2, 8),
            edge(3, 9),
            edge(5, 10),
            edge(6, 11),
        ]);
    }
    // Both forms have exactly twelve edges: furanose has five ring + two chain + five OH.
    Ok(StandaloneDGlucoseHaworthReceiptV1 {
        recipe,
        atoms,
        bonds,
    })
}

const fn atom(
    role: &'static str,
    element: &'static str,
    local: HaworthPoint,
) -> StandaloneHaworthAtomV1 {
    StandaloneHaworthAtomV1 {
        role,
        element,
        local,
    }
}
const fn edge(start: usize, end: usize) -> StandaloneHaworthBondV1 {
    StandaloneHaworthBondV1 {
        start,
        end,
        token: StandaloneHaworthBondTokenV1::N1,
        position: None,
    }
}
