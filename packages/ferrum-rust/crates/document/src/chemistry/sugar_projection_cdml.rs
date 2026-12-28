//! Preserve source chemistry while applying the selected sugar drawing convention.

use ferrum_chemistry::{BondOrder, BondStereo, MolGraph};
use ferrum_domain::haworth::{WedgeEdgeRole, ring_edge_role};
use ferrum_domain::sugar_projection::{Layout, chair, cyclic, fischer};
use std::collections::BTreeMap;
use thiserror::Error;

use super::{
    DocumentMoleculePreparationErrorV2, DocumentStereoLigandV1, DocumentStereoSemanticReportV1,
    DocumentTetrahedralStereoV1,
    complete_graph_document_preparation::{admit_tetrahedral_stereo_v2, persistable_bond_order_v2},
};
use crate::{
    CDML_NAMESPACE, DocumentBondOrderV1, DocumentBondPresentationV1 as Presentation,
    DocumentSession, MoleculeInsertionAtomV1, MoleculeInsertionBondV1, MoleculeInsertionV1,
    PersistentId, Point3V1, SessionOperationError, TypedDocument, TypedDocumentError, XmlDocument,
    generated_ids::GeneratedMoleculeIdentities,
    page_growth_v1::{PageGrowthV1, center_on_page},
    typed_molecule_insertion::{
        InsertionNames, PointDepthAttribute, append_atom, append_stereo_semantics,
    },
};

/// Conventional drawing form for a carbohydrate graph.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SugarProjectionStyleV1 {
    /// Cyclic Haworth form with its near ring edge emphasized.
    Haworth,
    /// Open-chain Fischer form.
    Fischer,
    /// Six-membered chair form.
    Chair,
}

impl SugarProjectionStyleV1 {
    pub(crate) fn cdml_token(self) -> &'static str {
        match self {
            Self::Haworth => "haworth",
            Self::Fischer => "fischer",
            Self::Chair => "chair",
        }
    }

    pub(crate) fn from_molecule(
        record: &crate::TypedRecord,
    ) -> Result<Option<Self>, TypedDocumentError> {
        let Some(token) = record.attribute("projection") else {
            return Ok(None);
        };
        [Self::Haworth, Self::Fischer, Self::Chair]
            .into_iter()
            .find(|style| style.cdml_token() == token)
            .map(Some)
            .ok_or_else(|| TypedDocumentError::UnsupportedProjection(token.to_owned()))
    }
}

/// Failure while projecting a source graph into editable carbohydrate CDML.
#[derive(Debug, Error)]
pub enum SugarProjectionCdmlErrorV1 {
    /// The source or its layout is outside the selected projection profile.
    #[error("{0}")]
    Layout(String),
    /// A source chemistry fact could not be represented faithfully.
    #[error(transparent)]
    Chemistry(#[from] DocumentMoleculePreparationErrorV2),
    /// A typed record could not be serialized.
    #[error(transparent)]
    Document(#[from] TypedDocumentError),
}

/// Project a configured source graph into editable CDML. The atom and bond
/// order match the graph, apart from explicit drawing hydrogens in Fischer form.
/// Haworth depth and condensation are presentation facts on the original edges.
/// Tetrahedral assignments follow source bond order, independent of perspective.
///
/// # Errors
///
/// Rejects an unsupported sugar, invalid layout or unrepresentable stereo.
pub fn sugar_projection_graph_cdml_v1(
    graph: &MolGraph,
    style: SugarProjectionStyleV1,
) -> Result<String, SugarProjectionCdmlErrorV1> {
    let layout = match style {
        SugarProjectionStyleV1::Haworth => cyclic::haworth(graph),
        SugarProjectionStyleV1::Fischer => fischer::fischer(graph),
        SugarProjectionStyleV1::Chair => chair::chair(graph),
    }
    .map_err(SugarProjectionCdmlErrorV1::Layout)?;
    const EMPTY_CDML: &str = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07"/>"#;
    let mut xml =
        XmlDocument::parse(EMPTY_CDML).expect("the empty carbohydrate document is well formed");
    let ids = GeneratedMoleculeIdentities {
        molecule: PersistentId::new("sugar").expect("valid molecule ID"),
        atoms: (0..graph.atoms().len() + layout.hydrogens.len())
            .map(|index| PersistentId::new(format!("a{index}")).expect("prefixed atom ID"))
            .collect(),
        bonds: (0..graph.bonds().len() + layout.hydrogens.len())
            .map(|index| PersistentId::new(format!("b{index}")).expect("prefixed bond ID"))
            .collect(),
    };
    let (transform, page_growth) = match style {
        SugarProjectionStyleV1::Haworth => (
            ProjectionTransform::new(&layout.points, &layout.hydrogens),
            None,
        ),
        SugarProjectionStyleV1::Fischer | SugarProjectionStyleV1::Chair => {
            ProjectionTransform::center_at_native_scale(&layout, EMPTY_CDML)?
        }
    };
    append_projection(&mut xml, &ids, graph, style, &layout, transform)?;
    let cdml = xml.to_xml().map_err(TypedDocumentError::from)?;
    match page_growth {
        Some(growth) => Ok(TypedDocument::parse(&cdml)?
            .with_paper_properties(&growth.patch())?
            .to_xml()
            .map_err(TypedDocumentError::from)?),
        None => Ok(cdml),
    }
}

impl TypedDocument {
    pub(crate) fn with_insert_standalone_haworth(
        &self,
        identities: &GeneratedMoleculeIdentities,
        graph: &MolGraph,
        layout: &Layout,
        anchor: Point3V1,
    ) -> Result<Self, SessionOperationError> {
        let mut candidate = self.detached_candidate()?;
        let transform = ProjectionTransform {
            origin: [anchor.x(), anchor.y(), anchor.z()],
            scale: 1.0,
        };
        append_projection(
            &mut candidate.detached_indexed_mut().xml,
            identities,
            graph,
            SugarProjectionStyleV1::Haworth,
            layout,
            transform,
        )
        .map_err(|error| {
            SessionOperationError::InvalidStandaloneHaworthInsertion(error.to_string())
        })?;
        Ok(Self::parse(&candidate.to_xml()?)?)
    }
}

fn projection_molecule(
    graph: &MolGraph,
    layout: &Layout,
    transform: ProjectionTransform,
    edges: &BTreeMap<[usize; 2], MoleculeInsertionBondV1>,
) -> Result<(MoleculeInsertionV1, DocumentStereoSemanticReportV1), SugarProjectionCdmlErrorV1> {
    let mut stereo = admit_tetrahedral_stereo_v2(graph)?;
    let mut atoms = Vec::new();
    let mut bonds = Vec::new();
    for (index, atom) in graph.atoms().iter().enumerate() {
        let materialized = layout.hydrogens.iter().any(|(parent, _)| *parent == index);
        let count = atom
            .explicit_hydrogens()
            .filter(|count| !materialized && (*count != 0 || atom.no_implicit()))
            .or_else(|| displayed_hydrogens(graph, layout, index));
        atoms.push(
            MoleculeInsertionAtomV1::new(
                atom.atomic_number().symbol(),
                transform.point(layout.points[index])?,
                atom.formal_charge().filter(|charge| *charge != 0),
                atom.isotope(),
                count,
            )
            .map_err(DocumentMoleculePreparationErrorV2::from)?
            .with_radical_electrons(atom.radical_electrons()),
        );
    }
    for (index, bond) in graph.bonds().iter().enumerate() {
        if bond.stereo() != BondStereo::None {
            return Err(DocumentMoleculePreparationErrorV2::UnsupportedStereoClass {
                bond_index: index,
            }
            .into());
        }
        let pair = [bond.start(), bond.end()];
        let drawn = if let Some(edge) = edges.get(&undirected(pair)) {
            edge.clone()
        } else if let Some(wedge) = layout
            .wedges
            .iter()
            .find(|wedge| undirected([wedge.center, wedge.ligand]) == undirected(pair))
        {
            let presentation = if wedge.toward {
                Presentation::SolidWedge
            } else {
                Presentation::HashedWedge
            };
            MoleculeInsertionBondV1::new_with_presentation(wedge.center, wedge.ligand, presentation)
        } else {
            let order = persistable_bond_order_v2(bond.order(), bond.start(), bond.end())?;
            MoleculeInsertionBondV1::new(bond.start(), bond.end(), order)
        };
        bonds.push(drawn);
    }
    for (parent, point) in &layout.hydrogens {
        // A Fischer H becomes a bonded atom. Its index follows every source
        // atom, so it takes the sentinel's last slot without changing parity.
        if *parent >= graph.atoms().len() {
            return Err(SugarProjectionCdmlErrorV1::Layout(
                "missing parent for drawing hydrogen".into(),
            ));
        }
        let hydrogen = atoms.len();
        if let Some(center) = stereo.iter_mut().find(|entry| entry.center() == *parent) {
            let mut ligands = *center.ligands();
            if ligands[3] != DocumentStereoLigandV1::ExplicitHydrogen {
                return Err(
                    DocumentMoleculePreparationErrorV2::UnrepresentableTetrahedral {
                        center: *parent,
                    }
                    .into(),
                );
            }
            ligands[3] = DocumentStereoLigandV1::Atom(hydrogen);
            *center = DocumentTetrahedralStereoV1::new(*parent, ligands, center.parity())?;
        }
        atoms.push(
            MoleculeInsertionAtomV1::new("H", transform.point(*point)?, None, None, None)
                .map_err(DocumentMoleculePreparationErrorV2::from)?,
        );
        bonds.push(MoleculeInsertionBondV1::new(
            *parent,
            hydrogen,
            DocumentBondOrderV1::Single,
        ));
    }
    let insertion =
        MoleculeInsertionV1::new(atoms, bonds).map_err(DocumentMoleculePreparationErrorV2::from)?;
    Ok((
        insertion,
        DocumentStereoSemanticReportV1::new(stereo, Vec::new()),
    ))
}

fn append_projection(
    xml: &mut XmlDocument,
    ids: &GeneratedMoleculeIdentities,
    graph: &MolGraph,
    style: SugarProjectionStyleV1,
    layout: &Layout,
    transform: ProjectionTransform,
) -> Result<(), SugarProjectionCdmlErrorV1> {
    if layout.points.len() != graph.atoms().len() {
        return Err(SugarProjectionCdmlErrorV1::Layout(
            "source atom positions are incomplete".to_owned(),
        ));
    }
    let edges = ring_edges(graph, layout)?;
    let (insertion, report) = projection_molecule(graph, layout, transform, &edges)?;
    if ids.atoms.len() != insertion.atoms().len() || ids.bonds.len() != insertion.bonds().len() {
        return Err(TypedDocumentError::InsertionIdentityCountMismatch.into());
    }
    let tree = &mut xml.tree;
    let root = tree
        .document_element(xml.document)
        .expect("the template has a root");
    let names = InsertionNames::new(tree, CDML_NAMESPACE.to_owned());
    let molecule = tree.new_element(names.molecule);
    tree.set_attribute(molecule, names.id, ids.molecule.as_str());
    let projection = tree.add_name("projection");
    tree.set_attribute(molecule, projection, style.cdml_token());
    tree.append(root, molecule)
        .map_err(TypedDocumentError::Mutation)?;

    let show = tree.add_name("show");
    let hydrogens = tree.add_name("hydrogens");
    let condensed = tree.add_name("condensed");
    for (index, atom) in insertion.atoms().iter().enumerate() {
        let node = append_atom(
            tree,
            molecule,
            &names,
            &ids.atoms[index],
            atom,
            PointDepthAttribute::NonZero,
        )?;
        if atom.element() == "C"
            && (layout.rings.iter().any(|cycle| cycle.contains(&index))
                || layout.wedges.iter().any(|wedge| wedge.center == index))
        {
            tree.set_attribute(node, show, "no");
        } else if index < graph.atoms().len() && displayed_hydrogens(graph, layout, index).is_some()
        {
            tree.set_attribute(node, hydrogens, "on");
        }
    }
    for (index, bond) in insertion.bonds().iter().enumerate() {
        let start = bond.start();
        let end = bond.end();
        let node = tree.new_element(names.bond);
        tree.set_attribute(node, names.id, ids.bonds[index].as_str());
        tree.set_attribute(node, names.start, ids.atoms[start].as_str());
        tree.set_attribute(node, names.end, ids.atoms[end].as_str());
        tree.set_attribute(node, names.bond_type, bond.presentation().cdml_token());
        if edges.contains_key(&undirected([start, end])) {
            let depth = match bond.presentation() {
                Presentation::Normal(_) => "back",
                _ => "front",
            };
            tree.set_attribute(node, names.haworth_position, depth);
        } else if !layout.rings.is_empty() && hydroxymethyl(graph, start, end)? {
            tree.set_attribute(node, condensed, "hydroxymethyl");
        }
        tree.append(molecule, node)
            .map_err(TypedDocumentError::Mutation)?;
    }
    if !report.is_empty() {
        append_stereo_semantics(tree, molecule, &names, &insertion, &report)?;
    }
    Ok(())
}

fn displayed_hydrogens(graph: &MolGraph, layout: &Layout, index: usize) -> Option<u16> {
    let atom = &graph.atoms()[index];
    let authored = atom.explicit_hydrogens().unwrap_or(0);
    if atom.atomic_number().get() == 6 {
        if layout.hydrogens.iter().any(|(parent, _)| *parent == index) {
            return None;
        }
        let mut valence = 0;
        let mut oxygen_neighbors = 0;
        for bond in graph.bonds() {
            let neighbor = if bond.start() == index {
                bond.end()
            } else if bond.end() == index {
                bond.start()
            } else {
                continue;
            };
            valence += bond_valence(bond);
            if graph.atoms()[neighbor].atomic_number().get() == 8 {
                oxygen_neighbors += 1;
            }
        }
        if oxygen_neighbors == 1 && valence == 2 {
            return Some(2);
        }
        return (!layout.hydrogens.is_empty() && valence < 4).then(|| 4 - valence);
    }
    if atom.atomic_number().get() != 8 {
        return None;
    }
    if authored != 0 {
        return Some(authored);
    }
    let valence = graph
        .bonds()
        .iter()
        .filter(|bond| bond.start() == index || bond.end() == index)
        .map(bond_valence)
        .sum::<u16>();
    (valence == 1 && atom.formal_charge().unwrap_or(0) == 0).then_some(1)
}

fn bond_valence(bond: &ferrum_chemistry::MolBond) -> u16 {
    match bond.order() {
        BondOrder::Single => 1,
        BondOrder::Double => 2,
        BondOrder::Triple => 3,
        BondOrder::Quadruple | BondOrder::Aromatic => 0,
    }
}

fn undirected([first, second]: [usize; 2]) -> [usize; 2] {
    [first.min(second), first.max(second)]
}

// Match by chemical identity but emit the template's direction. A reversed
// traversal of the SMILES must never flip the narrow end of a shoulder.
fn ring_edges(
    graph: &MolGraph,
    layout: &Layout,
) -> Result<BTreeMap<[usize; 2], MoleculeInsertionBondV1>, SugarProjectionCdmlErrorV1> {
    let mut edges = BTreeMap::new();
    for cycle in &layout.rings {
        for (index, &start) in cycle.iter().enumerate() {
            let end = cycle[(index + 1) % cycle.len()];
            let (from, to, presentation) = match ring_edge_role(index) {
                Some(WedgeEdgeRole::LeftShoulder) => (start, end, Presentation::SolidWedge),
                Some(WedgeEdgeRole::Center) => (start, end, Presentation::HaworthFront),
                Some(WedgeEdgeRole::RightShoulder) => (end, start, Presentation::SolidWedge),
                None => (
                    start,
                    end,
                    Presentation::Normal(DocumentBondOrderV1::Single),
                ),
            };
            let edge = MoleculeInsertionBondV1::new_with_presentation(from, to, presentation);
            if ferrum_domain::sugar_projection::bond_order(graph, start, end)
                != Some(BondOrder::Single)
                || edges.insert(undirected([start, end]), edge).is_some()
            {
                return Err(SugarProjectionCdmlErrorV1::Layout(
                    "ring edge must identify a unique single bond".into(),
                ));
            }
        }
    }
    Ok(edges)
}

fn hydroxymethyl(
    graph: &MolGraph,
    first: usize,
    second: usize,
) -> Result<bool, SugarProjectionCdmlErrorV1> {
    let (oxygen, carbon) = if graph.atoms()[first].atomic_number().get() == 8 {
        (first, second)
    } else {
        (second, first)
    };
    cyclic::is_terminal_methylol_oxygen(graph, oxygen, carbon)
        .map_err(SugarProjectionCdmlErrorV1::Layout)
}

struct ProjectionTransform {
    origin: [f64; 3],
    scale: f64,
}

impl ProjectionTransform {
    fn center_at_native_scale(
        layout: &Layout,
        empty_cdml: &str,
    ) -> Result<(Self, Option<PageGrowthV1>), SugarProjectionCdmlErrorV1> {
        let session =
            DocumentSession::load(empty_cdml).expect("the empty carbohydrate document loads");
        let observation = session
            .observe(0)
            .expect("the empty carbohydrate document has a paper projection");
        let positions = layout
            .points
            .iter()
            .chain(layout.hydrogens.iter().map(|(_, point)| point))
            .map(|&[x, y]| (x, y));
        let (_, offset, growth) =
            center_on_page(positions, observation.projection().paper_layout(), false)
                .map_err(DocumentMoleculePreparationErrorV2::from)?;
        let transform = Self {
            origin: [offset.x(), offset.y(), 0.0],
            scale: 1.0,
        };
        Ok((transform, growth))
    }

    fn new(points: &[[f64; 2]], hydrogens: &[(usize, [f64; 2])]) -> Self {
        let mut left = f64::INFINITY;
        let mut right = f64::NEG_INFINITY;
        let mut top = f64::INFINITY;
        let mut bottom = f64::NEG_INFINITY;
        for [x, y] in points
            .iter()
            .copied()
            .chain(hydrogens.iter().map(|(_, point)| *point))
        {
            left = left.min(x);
            right = right.max(x);
            top = top.min(y);
            bottom = bottom.max(y);
        }
        let scale = (480.0 / (right - left + 60.0))
            .min(680.0 / (bottom - top + 60.0))
            .min(1.0);
        Self {
            origin: [
                297.5 - (left + right) * scale / 2.0,
                421.0 - (top + bottom) * scale / 2.0,
                0.0,
            ],
            scale,
        }
    }

    fn point(&self, [x, y]: [f64; 2]) -> Result<Point3V1, DocumentMoleculePreparationErrorV2> {
        Ok(Point3V1::new(
            x * self.scale + self.origin[0],
            y * self.scale + self.origin[1],
            self.origin[2],
        )?)
    }
}
