//! Resolved animation drawings and chemistry-engine source projection.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

use ferrum_chemistry::{AtomChirality, ChemEngine, MolGraph};
use ferrum_document::DocumentBondOrderV1;
use ferrum_geometry::drawing_standard::{
    BOND_TO_LABEL_RATIO, COVALENT_H_BOND_FRACTION, LABEL_SIZE_PT,
};
use ferrum_geometry::{MoleculePlacementV1, Point2};

use super::{
    AtomId, BondRef, FrameAtom, FrameBond, FrameBounds, Point, ReactionCanvas, ReactionDocument,
    ReactionError, ReactionFrame, StructureSource, input,
};

const MAX_SOURCE_BYTES: usize = 1_048_576;

/// Resolve a named CDML asset owned by the caller.
///
/// The animation evaluator asks only for validated relative CDML names. A CLI
/// resolver may read regular files while an embedding application may return
/// caller-owned text from memory.
pub trait ReactionResolver {
    /// Return the complete CDML text for one safe relative filename.
    ///
    /// # Errors
    ///
    /// Returns [`ReactionError`] when the requested source cannot be supplied.
    fn resolve_cdml(&self, name: &str) -> Result<String, ReactionError>;
}

impl<F> ReactionResolver for F
where
    F: Fn(&str) -> Result<String, ReactionError>,
{
    fn resolve_cdml(&self, name: &str) -> Result<String, ReactionError> {
        self(name)
    }
}

impl ReactionResolver for BTreeMap<String, String> {
    fn resolve_cdml(&self, name: &str) -> Result<String, ReactionError> {
        self.get(name).cloned().ok_or_else(|| {
            ReactionError::Invalid(format!("reaction CDML source {name:?} is unavailable"))
        })
    }
}

/// Caller-owned source capabilities for one animation preparation.
pub struct ReactionSources<'a> {
    /// Resolver for named CDML drawings.
    pub resolver: &'a dyn ReactionResolver,
    /// Optional chemistry capability required by inline SMILES.
    pub chemistry: Option<&'a dyn ChemEngine>,
}

impl<'a> ReactionSources<'a> {
    /// Build a source bundle that admits external CDML only.
    #[must_use]
    pub const fn new(resolver: &'a dyn ReactionResolver) -> Self {
        Self {
            resolver,
            chemistry: None,
        }
    }

    /// Add an explicitly caller-owned chemistry capability for inline SMILES.
    #[must_use]
    pub const fn with_chemistry(mut self, chemistry: &'a dyn ChemEngine) -> Self {
        self.chemistry = Some(chemistry);
        self
    }
}

/// Retain source-only facts until a target has stable atom identities.
#[derive(Clone)]
pub(super) struct SourceFrame {
    pub frame: ReactionFrame,
    pub unmapped: bool,
    pub aromatic: Vec<usize>,
}

/// Prepared source frames cached by an exact source reference.
pub(super) struct SourceCache {
    frames: BTreeMap<String, SourceFrame>,
    admitted_bytes: usize,
}

impl SourceCache {
    /// Create an empty per-preparation source cache.
    #[must_use]
    pub(super) fn new() -> Self {
        Self {
            frames: BTreeMap::new(),
            admitted_bytes: 0,
        }
    }

    /// Resolve and project one structure source once.
    pub(super) fn frame(
        &mut self,
        source: &StructureSource,
        canvas: &ReactionCanvas,
        sources: &ReactionSources<'_>,
    ) -> Result<SourceFrame, ReactionError> {
        let key = source_key(source);
        if let Some(frame) = self.frames.get(&key) {
            if frame.frame.canvas != *canvas {
                return Err(ReactionError::Invalid(
                    "one structure source cannot be reused with different canvases".to_owned(),
                ));
            }
            return Ok(frame.clone());
        }

        let frame = match source {
            StructureSource::Cdml { cdml_file } => {
                validate_cdml_filename(cdml_file)?;
                let source = sources.resolver.resolve_cdml(cdml_file)?;
                self.admit_bytes(source.len(), &format!("CDML source {cdml_file:?}"))?;
                SourceFrame {
                    frame: input::frame_from_cdml(&source, canvas)?,
                    unmapped: false,
                    aromatic: Vec::new(),
                }
            }
            StructureSource::Smiles { smiles } => {
                self.admit_bytes(smiles.len(), "SMILES source")?;
                let chemistry = sources.chemistry.ok_or_else(|| {
                    ReactionError::Invalid(
                        "inline SMILES requires an admitted chemistry runtime".to_owned(),
                    )
                })?;
                let molecule = chemistry
                    .smiles_to_molecule_preserving_hydrogens(smiles)
                    .map_err(|error| ReactionError::Invalid(format!("reaction SMILES: {error}")))?;
                frame_from_smiles(molecule.molecule(), chemistry, canvas)?
            }
        };
        self.frames.insert(key, frame.clone());
        Ok(frame)
    }

    /// Set the drawing scale from the initial structure and each authored target.
    /// Repeated references share resolution but contribute at each occurrence.
    pub(super) fn label_size(&self, input: &ReactionDocument) -> f64 {
        let mut heavy = Vec::new();
        let mut hydrogen = Vec::new();
        for source in input.structures() {
            let frame = &self.frames[&source_key(source)].frame;
            for (_, length, to_hydrogen) in frame.measured_bonds() {
                if length == 0.0 {
                    continue;
                }
                if to_hydrogen {
                    hydrogen.push(length);
                } else {
                    heavy.push(length);
                }
            }
        }
        if !heavy.is_empty() {
            median(&mut heavy) / BOND_TO_LABEL_RATIO
        } else if !hydrogen.is_empty() {
            median(&mut hydrogen) / COVALENT_H_BOND_FRACTION / BOND_TO_LABEL_RATIO
        } else {
            canvas_placement_label_size(&input.canvas)
        }
    }

    fn admit_bytes(&mut self, bytes: usize, description: &str) -> Result<(), ReactionError> {
        let total = self.admitted_bytes.checked_add(bytes).ok_or_else(|| {
            ReactionError::Invalid("reaction sources exceed the source byte limit".to_owned())
        })?;
        if total > MAX_SOURCE_BYTES {
            return Err(ReactionError::Invalid(format!(
                "{description} makes unique reaction sources exceed {MAX_SOURCE_BYTES} bytes"
            )));
        }
        self.admitted_bytes = total;
        Ok(())
    }
}

fn median(lengths: &mut [f64]) -> f64 {
    lengths.sort_unstable_by(f64::total_cmp);
    let middle = lengths.len() / 2;
    if lengths.len().is_multiple_of(2) {
        lengths[middle - 1].midpoint(lengths[middle])
    } else {
        lengths[middle]
    }
}

// Fit 32 label sizes across and 16 down for inline placement and bondless scenes.
fn canvas_placement_label_size(canvas: &ReactionCanvas) -> f64 {
    (f64::from(canvas.width) / 32.0).min(f64::from(canvas.height) / 16.0)
}

fn source_key(source: &StructureSource) -> String {
    match source {
        StructureSource::Cdml { cdml_file } => format!("cdml:{cdml_file}"),
        StructureSource::Smiles { smiles } => format!("smiles:{smiles}"),
    }
}

fn validate_cdml_filename(name: &str) -> Result<(), ReactionError> {
    if name.trim().is_empty() || name.trim_start().starts_with('<') {
        return Err(ReactionError::Invalid(
            "CDML source must be a nonblank relative .cdml filename".to_owned(),
        ));
    }
    let path = Path::new(name);
    if path.extension().is_none_or(|extension| extension != "cdml")
        || path.is_absolute()
        || path
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(ReactionError::Invalid(format!(
            "CDML source {name:?} must be a relative .cdml filename without traversal"
        )));
    }
    Ok(())
}

fn frame_from_smiles(
    graph: &MolGraph,
    chemistry: &dyn ChemEngine,
    canvas: &ReactionCanvas,
) -> Result<SourceFrame, ReactionError> {
    if graph.coordinates().is_none() {
        return Err(ReactionError::Invalid(
            "reaction SMILES did not provide 2D coordinates".to_owned(),
        ));
    }
    let has_map = graph
        .atoms()
        .iter()
        .any(|atom| atom.atom_map_number().is_some());
    if has_map
        && graph
            .atoms()
            .iter()
            .any(|atom| atom.atom_map_number().is_none())
    {
        return Err(ReactionError::Invalid(
            "reaction SMILES must map every atom or none of them".to_owned(),
        ));
    }
    for (index, atom) in graph.atoms().iter().enumerate() {
        if atom.radical_electrons() != 0 || atom.chirality() == AtomChirality::Other {
            return Err(ReactionError::Invalid(format!(
                "reaction SMILES atom {} is outside the supported ordinary 2D profile",
                index + 1
            )));
        }
    }
    let mut seen_maps = BTreeSet::new();
    let ids = graph
        .atoms()
        .iter()
        .enumerate()
        .map(|(index, atom)| {
            let serial = atom.atom_map_number().unwrap_or((index + 1) as u32);
            if has_map && !seen_maps.insert(serial) {
                return Err(ReactionError::Invalid(format!(
                    "reaction SMILES repeats atom map number {serial}"
                )));
            }
            Ok(AtomId(format!("smiles/{serial}")))
        })
        .collect::<Result<Vec<_>, ReactionError>>()?;
    let anchor = Point2::new(
        f64::from(canvas.width) / 2.0,
        f64::from(canvas.height) / 2.0,
    )
    .map_err(|error| ReactionError::Invalid(format!("reaction canvas: {error}")))?;
    let bond_length = BOND_TO_LABEL_RATIO * canvas_placement_label_size(canvas);
    let placement = MoleculePlacementV1::new(bond_length, anchor)
        .map_err(|error| ReactionError::Invalid(format!("reaction SMILES placement: {error}")))?;
    let prepared = ferrum_document::prepare_complete_graph_for_document_v2(
        chemistry,
        &graph.clone().without_atom_maps(),
        placement,
    )
    .map_err(|error| ReactionError::Invalid(format!("reaction SMILES: {error}")))?;
    let prepared_atoms = prepared.molecule_insertion().atoms();
    if prepared_atoms.len() != graph.atoms().len() {
        return Err(ReactionError::Invalid(
            "reaction SMILES preparation changed atom cardinality".to_owned(),
        ));
    }
    let atoms = graph
        .atoms()
        .iter()
        .zip(ids)
        .zip(prepared_atoms)
        .map(|((atom, id), prepared_atom)| FrameAtom {
            id,
            element: atom.atomic_number().symbol().to_owned(),
            explicit_hydrogens: atom
                .explicit_hydrogens()
                .filter(|count| *count != 0 || atom.no_implicit())
                .map(u32::from),
            charge: atom.formal_charge().unwrap_or(0),
            isotope: atom.isotope().map(u32::from),
            position: Point {
                x: prepared_atom.position().x(),
                y: prepared_atom.position().y(),
            },
            marks: Vec::new(),
            hydrogen_side: None,
            entity_attachment: None,
        })
        .collect::<Vec<_>>();
    // Bond order and stereo indices belong to the same prepared drawing.
    // This also uses the chemistry engine's Kekule assignment for aromatic rings.
    let bonds = prepared
        .molecule_insertion()
        .bonds()
        .iter()
        .map(|bond| FrameBond {
            haworth: None,
            bond: BondRef {
                a: atoms[bond.start()].id.clone(),
                b: atoms[bond.end()].id.clone(),
            },
            order: match bond.order() {
                DocumentBondOrderV1::Single => 1,
                DocumentBondOrderV1::Double => 2,
                DocumentBondOrderV1::Triple => 3,
            },
        })
        .collect::<Vec<_>>();
    let stereo = super::stereo::from_source(
        prepared.stereo_semantics(),
        prepared.stereo_depictions(),
        &atoms,
        &bonds,
    )?;
    let origin = Point { x: 0.0, y: 0.0 };
    let mut frame = ReactionFrame {
        at_ms: 0,
        canvas: canvas.clone(),
        label_size: LABEL_SIZE_PT,
        atoms,
        bonds,
        stereo,
        highlights: Vec::new(),
        arrows: Vec::new(),
        transitions: Vec::new(),
        entities: Vec::new(),
        molecule_names: Vec::new(),
        accents: Vec::new(),
        bounds: FrameBounds {
            min: origin,
            max: origin,
        },
    };
    super::frames::update_bounds(&mut frame)?;
    // Directed presentations can reverse endpoints, so match unordered pairs.
    let pair = |a: usize, b: usize| (a.min(b), a.max(b));
    let aromatic_pairs = graph
        .bonds()
        .iter()
        .filter(|b| b.is_aromatic())
        .map(|b| pair(b.start(), b.end()))
        .collect::<BTreeSet<_>>();
    let aromatic = prepared
        .molecule_insertion()
        .bonds()
        .iter()
        .enumerate()
        .filter(|(_, b)| aromatic_pairs.contains(&pair(b.start(), b.end())))
        .map(|(index, _)| index)
        .collect();
    Ok(SourceFrame {
        frame,
        unmapped: !has_map,
        aromatic,
    })
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, collections::BTreeMap};

    use ferrum_chemistry::{
        AtomicNumber, BondOrder, ChemistryError, Coordinates, KekulizeOptions, MolAtom, MolBond,
        MolGraph, Point2 as ChemistryPoint2, SmilesMolecule,
    };

    use super::*;

    struct TestChemistry {
        molecule: SmilesMolecule,
    }

    struct CountingResolver {
        reads: Cell<u32>,
    }

    impl ReactionResolver for CountingResolver {
        fn resolve_cdml(&self, _: &str) -> Result<String, ReactionError> {
            self.reads.set(self.reads.get() + 1);
            Ok(r#"<cdml xmlns="urn:ferrum:cdml" version="26.07">
                <molecule id="m"><atom id="c" name="C"><point x="10" y="10"/></atom></molecule>
            </cdml>"#
                .to_owned())
        }
    }

    impl ChemEngine for TestChemistry {
        fn smiles_to_molecule(&self, _: &str) -> Result<SmilesMolecule, ChemistryError> {
            Ok(self.molecule.clone())
        }

        fn smiles_to_molecule_preserving_hydrogens(
            &self,
            _: &str,
        ) -> Result<SmilesMolecule, ChemistryError> {
            Ok(self.molecule.clone())
        }

        fn generate_2d_coordinates(&self, _: &MolGraph) -> Result<Coordinates, ChemistryError> {
            unreachable!("source projection uses supplied chemistry coordinates")
        }

        fn kekulize(&self, _: &MolGraph, _: KekulizeOptions) -> Result<MolGraph, ChemistryError> {
            unreachable!("source projection does not kekulize supplied ordinary graphs")
        }
    }

    fn ordinary_molecule() -> SmilesMolecule {
        let atoms = ["C", "C", "O", "H"]
            .into_iter()
            .map(|symbol| {
                MolAtom::new(
                    AtomicNumber::from_symbol(symbol).expect("element"),
                    None,
                    None,
                    Some(0),
                    false,
                )
                .expect("atom")
            })
            .collect();
        let bonds = vec![
            MolBond::new(0, 1, BondOrder::Single, false),
            MolBond::new(1, 2, BondOrder::Single, false),
            MolBond::new(2, 3, BondOrder::Single, false),
        ];
        let coordinates = Coordinates::new(vec![
            ChemistryPoint2::new(0.0, 0.0).expect("point"),
            ChemistryPoint2::new(1.0, 0.0).expect("point"),
            ChemistryPoint2::new(2.0, 0.0).expect("point"),
            ChemistryPoint2::new(3.0, 0.0).expect("point"),
        ]);
        SmilesMolecule::new(
            "CCO[H]",
            MolGraph::new(atoms, bonds, Some(coordinates)).expect("graph"),
        )
        .expect("molecule")
    }

    #[test]
    fn rejects_unsafe_cdml_source_names() {
        for name in ["", "../water.cdml", "/water.cdml", "water.xml", "<cdml />"] {
            assert!(validate_cdml_filename(name).is_err(), "accepted {name:?}");
        }
        assert!(validate_cdml_filename("structures/water.cdml").is_ok());
    }

    #[test]
    fn map_resolver_keeps_callers_in_control_of_source_text() {
        let resolver = BTreeMap::from([("water.cdml".to_owned(), "<cdml/>".to_owned())]);
        assert_eq!(
            resolver.resolve_cdml("water.cdml").expect("source"),
            "<cdml/>"
        );
        assert!(resolver.resolve_cdml("missing.cdml").is_err());
    }

    #[test]
    fn projects_ordinary_smiles_into_stable_source_order_ids() {
        let resolver = BTreeMap::new();
        let chemistry = TestChemistry {
            molecule: ordinary_molecule(),
        };
        let sources = ReactionSources::new(&resolver).with_chemistry(&chemistry);
        let source = StructureSource::Smiles {
            smiles: "CCO[H]".to_owned(),
        };
        let frame = SourceCache::new()
            .frame(&source, &ReactionCanvas::default(), &sources)
            .expect("ordinary SMILES frame")
            .frame;
        assert_eq!(frame.atoms.len(), 4);
        assert_eq!(frame.atoms[0].id.as_str(), "smiles/1");
        assert_eq!(frame.atoms[2].id.as_str(), "smiles/3");
        assert_eq!(frame.atoms[3].id.as_str(), "smiles/4");
        assert!(
            frame
                .atoms
                .iter()
                .all(|atom| atom.explicit_hydrogens.is_none())
        );
        assert_eq!(frame.bonds.len(), 3);
        let smaller = ReactionCanvas {
            width: frame.canvas.width / 2,
            height: frame.canvas.height / 2,
            ..frame.canvas.clone()
        };
        let half = SourceCache::new()
            .frame(&source, &smaller, &sources)
            .expect("half-size SMILES frame")
            .frame;
        for pose in [&frame, &half] {
            let bond_length = BOND_TO_LABEL_RATIO * canvas_placement_label_size(&pose.canvas);
            for (_, length, to_hydrogen) in pose.measured_bonds() {
                let expected = if to_hydrogen {
                    bond_length * COVALENT_H_BOND_FRACTION
                } else {
                    bond_length
                };
                assert!((length - expected).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn resolves_a_reused_cdml_source_once() {
        let resolver = CountingResolver {
            reads: Cell::new(0),
        };
        let sources = ReactionSources::new(&resolver);
        let source = StructureSource::Cdml {
            cdml_file: "structures/carbon.cdml".to_owned(),
        };
        let mut cache = SourceCache::new();
        cache
            .frame(&source, &ReactionCanvas::default(), &sources)
            .expect("first source frame");
        cache
            .frame(&source, &ReactionCanvas::default(), &sources)
            .expect("cached source frame");
        assert_eq!(resolver.reads.get(), 1);
    }
}
