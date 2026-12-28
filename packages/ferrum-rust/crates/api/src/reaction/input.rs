//! Admission of Ferrum CDML into the reaction frame's explicit graph.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Display;

use ferrum_chemistry::AtomicNumber;
use ferrum_core::{BondOrder, BondStyle};
use ferrum_document::{
    DocumentBondPresentationV1, DocumentSession, TypedClass, TypedDocument, TypedRecord,
    UnrecognizedNode, document_operation_budget_v1,
};
use ferrum_document_projection::{
    AtomMarkKindV1, AtomProjectionV1, BondEndpointKindV1, BondProjectionV1,
    DocumentHaworthPositionV1,
};
use ferrum_geometry::drawing_standard::LABEL_SIZE_PT;

use super::{
    AtomId, BondRef, FrameAtom, FrameBond, FrameBounds, FrameMark, HaworthEdge, Point,
    ReactionCanvas, ReactionError, ReactionFrame, frames,
};

// Qualified selectors repeat molecule IDs on several records and every endpoint.
const MAX_SOURCE_ID_BYTES: usize = 128;

/// Project one complete authored CDML scene into immutable reaction facts.
///
/// File and memory ownership stay at the source resolver boundary. This function
/// admits only already-resolved CDML text, so the reaction evaluator cannot
/// obtain filesystem access through a drawing reference.
pub(super) fn frame_from_cdml(
    document_source: &str,
    canvas: &ReactionCanvas,
) -> Result<ReactionFrame, ReactionError> {
    frame_with_source_stereo(document_source, canvas, |_| {})
}

/// Authored marks retain their molecule-local indices even after frames are combined.
pub(super) struct MoleculeStereo {
    pub(super) molecule_id: String,
    pub(super) atoms: std::ops::Range<usize>,
    pub(super) bonds: std::ops::Range<usize>,
    pub(super) semantics: ferrum_document::DocumentStereoSemanticReportV1,
    pub(super) depictions: Option<ferrum_document::DocumentStereoDepictionReportV1>,
}

pub(super) fn frame_with_source_stereo(
    document_source: &str,
    canvas: &ReactionCanvas,
    mut retain: impl FnMut(MoleculeStereo),
) -> Result<ReactionFrame, ReactionError> {
    let (document, source_ids) =
        TypedDocument::stage_molecule_local_ids(document_source, document_operation_budget_v1())
            .map_err(source_error)?;
    validate_source_profile(document.root())?;

    let haworth_molecules: HashSet<_> = document
        .root()
        .children_of(TypedClass::Molecule)
        .filter(|record| record.attribute("projection") == Some("haworth"))
        .filter_map(|record| record.attribute("id").map(str::to_owned))
        .collect();
    let session = DocumentSession::from_admitted_document(document).map_err(source_error)?;
    let observation = session.observe(0).map_err(source_error)?;
    let projection = observation.projection();
    if let Some(issue) = projection.issues().first() {
        return Err(source_error(format!(
            "{}: {}",
            issue.path(),
            issue.detail()
        )));
    }

    let mut atoms = Vec::new();
    let mut bonds = Vec::new();
    let mut stereo = Vec::new();
    for molecule in projection.molecules() {
        let molecule_id = source_id(molecule.source_id(), "molecule")?;
        if molecule.atoms().is_empty() {
            return Err(source_error(format!(
                "molecule {molecule_id:?} has no atoms"
            )));
        }
        let atom_start = atoms.len();
        for atom in molecule.atoms() {
            atoms.push(project_atom(molecule_id, atom, &source_ids)?);
        }
        let bond_start = bonds.len();
        let mut bond_pairs = HashSet::new();
        let mut directed_sources = Vec::new();
        for (bond_index, bond) in molecule.bonds().iter().enumerate() {
            if bond.haworth_position().is_some() {
                if !haworth_molecules.contains(molecule_id) {
                    return Err(source_error(format!(
                        "bond depth requires a Haworth projection in {molecule_id}"
                    )));
                }
            } else if let Some(source_type @ ("w1" | "h1")) = bond.source_type() {
                directed_sources.push((bond_index, source_type));
            }
            let frame_bond = project_bond(molecule_id, bond, &source_ids)?;
            let (a, b) = (bond.start().source_id(), bond.end().source_id());
            if !bond_pairs.insert((a.min(b), a.max(b))) {
                return Err(source_error(format!(
                    "duplicate bond in molecule {molecule_id:?}"
                )));
            }
            bonds.push(frame_bond);
        }
        let semantics = observation
            .molecule_stereo_semantics_v1(molecule.document_object_id())
            .map_err(source_error)?;
        let depictions = observation
            .molecule_stereo_depictions_v1(molecule.document_object_id())
            .map_err(source_error)?;
        validate_directed_sources(molecule_id, &directed_sources, depictions.as_ref())?;
        stereo.extend(super::stereo::from_source(
            semantics.as_ref(),
            depictions.as_ref(),
            &atoms[atom_start..],
            &bonds[bond_start..],
        )?);
        if let Some(semantics) = semantics
            && (depictions.is_some() || !semantics.double_bonds().is_empty())
        {
            retain(MoleculeStereo {
                molecule_id: molecule_id.to_owned(),
                atoms: atom_start..atoms.len(),
                bonds: bond_start..bonds.len(),
                semantics,
                depictions,
            });
        }
    }

    let origin = Point { x: 0.0, y: 0.0 };
    let mut frame = ReactionFrame {
        at_ms: 0,
        canvas: canvas.clone(),
        label_size: LABEL_SIZE_PT,
        atoms,
        bonds,
        stereo,
        transitions: Vec::new(),
        entities: Vec::new(),
        molecule_names: Vec::new(),
        accents: Vec::new(),
        highlights: Vec::new(),
        arrows: Vec::new(),
        bounds: FrameBounds {
            min: origin,
            max: origin,
        },
    };
    frames::update_bounds(&mut frame)?;
    Ok(frame)
}

fn validate_directed_sources(
    molecule_id: &str,
    sources: &[(usize, &str)],
    depictions: Option<&ferrum_document::DocumentStereoDepictionReportV1>,
) -> Result<(), ReactionError> {
    let directed = depictions.map_or(&[][..], |report| report.directed_bonds());
    if sources.len() != directed.len() {
        return Err(source_error(format!(
            "molecule {molecule_id:?} has unsupported type w1/h1 without matching typed stereo facts"
        )));
    }
    for &(bond_index, source_type) in sources {
        let expected = match source_type {
            "w1" => DocumentBondPresentationV1::SolidWedge,
            "h1" => DocumentBondPresentationV1::HashedWedge,
            _ => unreachable!("caller retains only wedge/hash source types"),
        };
        directed
            .iter()
            .find(|depiction| depiction.bond_index() == bond_index)
            .filter(|depiction| depiction.presentation() == expected)
            .ok_or_else(|| {
                source_error(format!(
                    "molecule {molecule_id:?} has an incompatible {source_type} stereo depiction"
                ))
            })?;
    }
    Ok(())
}

// Check source cardinalities and chemistry before the render projection can
// drop compatible CDML records that the reaction frame cannot represent.
fn validate_source_profile(record: &TypedRecord) -> Result<(), ReactionError> {
    if let Some(diagnostic) = record.diagnostics().first() {
        return Err(source_error(format!(
            "{}: {}",
            record.path(),
            diagnostic.message()
        )));
    }
    if let Some(attribute) = record.unknown_attributes().first() {
        return Err(source_error(format!(
            "{}: unsupported attribute {:?}",
            record.path(),
            attribute.qualified_name()
        )));
    }
    for child in record.unrecognized_children() {
        match child.node() {
            UnrecognizedNode::Text(text) if text.trim().is_empty() => {}
            UnrecognizedNode::Comment(_) => {}
            UnrecognizedNode::Element { name, .. }
                if record.class() == TypedClass::Molecule
                    && matches!(name.local_name(), "stereoSemantics" | "stereoDepictions") => {}
            UnrecognizedNode::Element { name, .. } => {
                return Err(source_error(format!(
                    "{}: unsupported child element {:?}",
                    record.path(),
                    name.local_name()
                )));
            }
            _ => {
                return Err(source_error(format!(
                    "{}: unsupported content",
                    record.path()
                )));
            }
        }
    }
    for child in record.typed_children() {
        use TypedClass as Class;
        let child = child.record();
        match (record.class(), child.class()) {
            (Class::Cdml, Class::Molecule)
            | (Class::Molecule, Class::Atom | Class::Bond)
            | (Class::Atom, Class::Point | Class::Mark) => validate_source_profile(child)?,
            (
                Class::Cdml,
                Class::Info | Class::Metadata | Class::Standard | Class::Paper | Class::Viewport,
            )
            | (Class::Molecule, Class::Template)
            | (Class::Atom, Class::Font) => {}
            _ => {
                return Err(source_error(format!(
                    "{}: unsupported {} record",
                    child.path(),
                    child.class().name()
                )));
            }
        }
    }
    Ok(())
}

fn project_atom(
    molecule_id: &str,
    atom: &AtomProjectionV1,
    source_ids: &BTreeMap<String, String>,
) -> Result<FrameAtom, ReactionError> {
    let atom_id = source_id(restore_atom_id(atom.source_id(), source_ids), "atom")?;
    let id = AtomId(format!("{molecule_id}/{atom_id}"));
    let element = atom
        .element()
        .ok_or_else(|| source_error(format!("atom {:?} requires an element", id.0)))?;
    AtomicNumber::from_symbol(element)
        .map_err(|error| source_error(format!("{}: {error}", id.0)))?;
    if atom.multiplicity().unwrap_or(1) != 1
        || atom.valence().is_some()
        || atom.free_sites().unwrap_or(0) != 0
        || atom.position().z() != 0.0
        || atom.isotope() == Some(0)
    {
        return Err(source_error(format!(
            "atom {:?} has unsupported multiplicity, valence, free sites, depth, or isotope",
            id.0
        )));
    }

    let mut marks = Vec::new();
    for mark in atom.marks() {
        let dotted = match mark.kind() {
            AtomMarkKindV1::Electronpair => false,
            AtomMarkKindV1::DottedElectronpair => true,
            kind => {
                return Err(source_error(format!(
                    "atom {:?} has unsupported mark type {:?}",
                    id.0,
                    kind.as_str()
                )));
            }
        };
        let (sin, cos) = mark.angle_degrees().to_radians().sin_cos();
        marks.push(FrameMark {
            id: format!("{}:{}", mark.kind().as_str(), mark.same_type_ordinal()),
            offset: Point {
                x: mark.radial_offset() * cos,
                y: mark.radial_offset() * sin,
            },
            size: mark.size().value(),
            stroke_width: mark.line_width().value(),
            dotted,
        });
    }

    Ok(FrameAtom {
        id,
        element: element.to_owned(),
        explicit_hydrogens: atom.explicit_hydrogens().map(u32::from),
        charge: atom.formal_charge().unwrap_or(0),
        isotope: atom.isotope().map(u32::from),
        position: Point {
            x: atom.position().x(),
            y: atom.position().y(),
        },
        marks,
        hydrogen_side: None,
        entity_attachment: None,
    })
}

fn project_bond(
    molecule_id: &str,
    bond: &BondProjectionV1,
    source_ids: &BTreeMap<String, String>,
) -> Result<FrameBond, ReactionError> {
    let start = source_id(
        restore_atom_id(bond.start().source_id(), source_ids),
        "bond start",
    )?;
    let end = source_id(
        restore_atom_id(bond.end().source_id(), source_ids),
        "bond end",
    )?;
    if bond.start().kind() != BondEndpointKindV1::Atom
        || bond.end().kind() != BondEndpointKindV1::Atom
    {
        return Err(source_error(format!(
            "bond in molecule {molecule_id:?} requires two local atoms"
        )));
    }
    if start == end {
        return Err(source_error(format!(
            "atom {molecule_id}/{start} has a self-bond"
        )));
    }
    use DocumentHaworthPositionV1::{Back, Front};
    let (order, haworth) = match (
        bond.source_type(),
        bond.order(),
        bond.style(),
        bond.haworth_position(),
    ) {
        (Some("n1"), Some(BondOrder::Single), Some(BondStyle::Normal), Some(Back)) => {
            (1, Some(HaworthEdge::Back))
        }
        (Some("q1"), Some(BondOrder::Single), Some(BondStyle::HaworthFront), Some(Front)) => {
            (1, Some(HaworthEdge::FrontStroke))
        }
        (Some("w1"), Some(BondOrder::Single), Some(BondStyle::Wedge), Some(Front)) => {
            (1, Some(HaworthEdge::FrontWedge))
        }
        (Some("n1"), Some(BondOrder::Single), Some(BondStyle::Normal), None)
        | (Some("w1"), Some(BondOrder::Single), Some(BondStyle::Wedge), None)
        | (Some("h1"), Some(BondOrder::Single), Some(BondStyle::Hashed), None) => (1, None),
        (Some("n2"), Some(BondOrder::Double), Some(BondStyle::Normal), None) => (2, None),
        (Some("n3"), Some(BondOrder::Triple), Some(BondStyle::Normal), None) => (3, None),
        _ => {
            return Err(source_error(format!(
                "bond {molecule_id}/{start} to {molecule_id}/{end} has unsupported type {:?} or depth",
                bond.source_type()
            )));
        }
    };
    Ok(FrameBond {
        haworth,
        bond: BondRef {
            a: AtomId(format!("{molecule_id}/{start}")),
            b: AtomId(format!("{molecule_id}/{end}")),
        },
        order,
    })
}

fn restore_atom_id<'a>(
    id: Option<&'a str>,
    source_ids: &'a BTreeMap<String, String>,
) -> Option<&'a str> {
    id.map(|id| source_ids.get(id).map_or(id, String::as_str))
}

fn source_id<'a>(value: Option<&'a str>, kind: &str) -> Result<&'a str, ReactionError> {
    let id = value
        .filter(|id| !id.trim().is_empty() && !id.contains('/'))
        .ok_or_else(|| source_error(format!("{kind} needs a nonblank, slash-free source ID")))?;
    if id.len() > MAX_SOURCE_ID_BYTES {
        return Err(source_error(format!(
            "{kind} source ID exceeds {MAX_SOURCE_ID_BYTES} UTF-8 bytes"
        )));
    }
    Ok(id)
}

fn source_error(detail: impl Display) -> ReactionError {
    ReactionError::Invalid(format!("reaction CDML: {detail}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cdml(body: &str) -> String {
        format!("<cdml xmlns=\"urn:ferrum:cdml\" version=\"26.07\">{body}</cdml>")
    }

    fn frame(body: &str) -> Result<ReactionFrame, ReactionError> {
        frame_from_cdml(&cdml(body), &ReactionCanvas::default())
    }

    #[test]
    fn preserves_source_identity_graph_hydrogen_presence_and_relative_marks() {
        let source = cdml(
            r#"<molecule id="m1">
                <atom id="o1" name="O" charge="-1" isotope="18" explicit_hydrogens="0">
                    <point x="2.54cm" y="40"/>
                    <mark type="electronpair" x="69" y="36" size="6" line_width="2"/>
                    <mark type="dotted_electronpair" x="74" y="41" size="4"/>
                    <mark type="electronpair" x="69" y="44" size="6"/>
                </atom>
                <atom id="c1" name="C"><point x="110" y="40"/></atom>
                <bond id="b1" start="c1" end="o1" type="n1"/>
            </molecule>
            <molecule id="hydroxide">
                <atom id="o1" name="O" charge="-1" explicit_hydrogens="1">
                    <point x="40" y="90"/>
                </atom>
            </molecule>"#,
        );
        let canvas = ReactionCanvas::default();
        let frame =
            frame_from_cdml(&source, &canvas).expect("native CDML produces the initial frame");
        assert_eq!(frame.canvas, canvas);
        assert_eq!(frame.at_ms, 0);
        assert_eq!(frame.atoms.len(), 3);
        let oxygen = &frame.atoms[0];
        assert_eq!(oxygen.id.as_str(), "m1/o1");
        assert_eq!(oxygen.element, "O");
        assert_eq!(oxygen.isotope, Some(18));
        assert_eq!(oxygen.explicit_hydrogens, Some(0));
        assert!((oxygen.position.x - 72.0).abs() < 1e-12);
        let pairs = &oxygen.marks;
        let mark_ids: Vec<&str> = pairs.iter().map(|mark| mark.id.as_str()).collect();
        assert_eq!(
            mark_ids,
            ["electronpair:0", "dotted_electronpair:0", "electronpair:1"]
        );
        assert!(!pairs[0].dotted);
        assert!(pairs[1].dotted);
        assert!((pairs[0].offset.x + 3.0).abs() < 1e-12);
        assert!((pairs[0].offset.y + 4.0).abs() < 1e-12);
        assert_eq!(pairs[0].size, 6.0);
        assert_eq!(pairs[0].stroke_width, 2.0);
        assert_eq!(frame.atoms[1].explicit_hydrogens, None);
        assert_eq!(frame.atoms[2].id.as_str(), "hydroxide/o1");
        assert_eq!(frame.atoms[2].explicit_hydrogens, Some(1));
        assert_eq!(frame.atoms[2].charge, -1);
        assert_eq!(frame.bonds.len(), 1);
        assert_eq!(frame.bonds[0].bond.a.as_str(), "m1/c1");
        assert_eq!(frame.bonds[0].bond.b.as_str(), "m1/o1");
        assert_eq!(frame.bonds[0].order, 1);
        assert_eq!(frame.bounds.min, Point { x: 40.0, y: 40.0 });
        assert_eq!(frame.bounds.max, Point { x: 110.0, y: 90.0 });
    }

    #[test]
    fn rejects_chemistry_or_ambiguity_lost_by_projection() {
        for (body, expected) in [
            ("", "must contain at least one atom"),
            (r#"<molecule id="m"/>"#, "has no supported molecular vertex"),
            (
                r#"<molecule id="m"><atom id="a" name="O"><point x="1" y="2"/><point x="3" y="4"/></atom></molecule>"#,
                "has more than",
            ),
            (
                r#"<molecule id="m"><atom id="a" name="O" explicit_hydrogens="bad"><point x="1" y="2"/></atom></molecule>"#,
                "explicit_hydrogens",
            ),
            (
                r#"<molecule id="m"><atom id="a" name="O"><point x="1" y="2"/><mark type="radical"/></atom></molecule>"#,
                "unsupported mark type",
            ),
            (
                r#"<molecule id="m"><atom id="a" name="O"><point x="1" y="2"/><wildcard/></atom></molecule>"#,
                "unsupported child element",
            ),
            (
                r#"<molecule id="m"><query id="q" name="*"><point x="1" y="2"/></query></molecule>"#,
                "unsupported molecule/query",
            ),
            (
                r#"<molecule id="m">
                    <atom id="a" name="C"><point x="1" y="2"/></atom>
                    <atom id="b" name="C"><point x="3" y="4"/></atom>
                    <bond id="b1" start="a" end="b" type="w1"/>
                </molecule>"#,
                "unsupported type",
            ),
            (
                r#"<molecule id="m">
                    <atom id="a" name="C"><point x="1" y="2"/></atom>
                    <atom id="b" name="C"><point x="3" y="4"/></atom>
                    <bond id="b1" start="a" end="b" type="n1"/>
                    <bond id="b2" start="b" end="a" type="n1"/>
                </molecule>"#,
                "duplicate bond",
            ),
            (
                r#"<molecule id="m"><atom id="a" name="C"><point x="1" y="2"/></atom><atom id="a" name="O"><point x="3" y="4"/></atom></molecule>"#,
                "duplicate",
            ),
            (
                r#"<molecule id="m/1"><atom id="a" name="C"><point x="1" y="2"/></atom></molecule>"#,
                "slash-free",
            ),
        ] {
            let error = frame(body).expect_err(body).to_string();
            assert!(
                error.contains(expected),
                "expected {expected:?} in {error:?}"
            );
        }
    }

    #[test]
    fn rejects_oversized_source_ids_before_qualifying_atom_selectors() {
        let long_id = "m".repeat(MAX_SOURCE_ID_BYTES + 1);
        let source = cdml(&format!(
            r#"<molecule id="{long_id}"><atom id="a" name="C"><point x="1" y="2"/></atom></molecule>"#
        ));
        let error = frame_from_cdml(&source, &ReactionCanvas::default()).expect_err("overlong ID");
        assert!(error.to_string().contains("source ID exceeds"));
    }

    #[test]
    fn local_atom_and_bond_staging_reserves_authored_ids_and_unresolved_references() {
        let source = cdml(
            r#"<molecule id="m1">
                <atom id="local" name="C"><point x="20" y="40"/></atom>
                <atom id="ferrum-reaction-stage-record-0" name="O"><point x="60" y="40"/></atom>
                <bond id="b1" start="local" end="ferrum-reaction-stage-record-0" type="n1"/>
            </molecule>
            <molecule id="m2">
                <atom id="local" name="O"><point x="120" y="40"/></atom>
                <atom id="other" name="C"><point x="160" y="40"/></atom>
                <bond id="b1" start="local" end="other" type="n1"/>
            </molecule>"#,
        );
        assert!(
            TypedDocument::parse(&source).is_err(),
            "ordinary document admission still requires globally unique IDs"
        );
        let frame = frame_from_cdml(&source, &ReactionCanvas::default())
            .expect("the authored alias-like atom ID stays distinct");
        assert_eq!(frame.atoms[0].id.as_str(), "m1/local");
        assert_eq!(
            frame.atoms[1].id.as_str(),
            "m1/ferrum-reaction-stage-record-0"
        );
        assert_eq!(frame.atoms[2].id.as_str(), "m2/local");
        assert_eq!(frame.bonds[0].bond.b, frame.atoms[1].id);
        assert_eq!(frame.bonds[1].bond.a.as_str(), "m2/local");
        assert_eq!(frame.bonds[1].bond.b.as_str(), "m2/other");

        let dangling = source.replace(
            "start=\"local\" end=\"ferrum-reaction-stage-record-0\"",
            "start=\"ferrum-reaction-stage-record-0\" end=\"ferrum-reaction-stage-record-3\"",
        );
        let error = frame_from_cdml(&dangling, &ReactionCanvas::default())
            .expect_err("the missing target remains unresolved");
        assert!(error.to_string().contains("ferrum-reaction-stage-record-3"));

        let duplicate = source.replacen(
            "</molecule>",
            r#"<bond id="b1" start="ferrum-reaction-stage-record-0" end="local" type="n1"/>
            </molecule>"#,
            1,
        );
        let error = frame_from_cdml(&duplicate, &ReactionCanvas::default())
            .expect_err("bond IDs must be unique per molecule");
        assert!(error.to_string().contains("duplicate source identifier"));
    }
}
