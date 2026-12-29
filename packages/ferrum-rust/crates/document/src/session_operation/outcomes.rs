use super::*;
use crate::{
    DocumentCompactGroupMaterializationResultV1, DocumentMoleculeHydrogenMaterializationResultV1,
    DocumentObjectIdV1,
};

/// Immutable result of one accepted session mutation or history transition.
///
/// The enclosed observation is created after the authoritative state transition.
/// Frontends must derive all follow-on projection and render facts from this one
/// revision- and digest-bound value rather than re-reading separate session views.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionOperationResult {
    observation: SessionDocumentObservationV1,
    outcome: SessionOperationOutcome,
}

impl SessionOperationResult {
    pub(crate) fn new(observation: SessionDocumentObservationV1) -> Self {
        Self {
            observation,
            outcome: SessionOperationOutcome::Standard,
        }
    }

    pub(crate) fn with_outcome(mut self, outcome: SessionOperationOutcome) -> Self {
        self.outcome = outcome;
        self
    }

    /// Return the complete post-operation observation.
    #[must_use]
    pub fn observation(&self) -> &SessionDocumentObservationV1 {
        &self.observation
    }

    /// Borrow the operation-specific facts accompanying the authoritative observation.
    #[must_use]
    pub const fn outcome(&self) -> &SessionOperationOutcome {
        &self.outcome
    }
}

/// Semantic facts that become authoritative only after a session operation commits.
#[derive(Clone, Debug, PartialEq)]
pub enum SessionOperationOutcome {
    /// Existing operations have no operation-specific post-commit facts.
    Standard,
    /// Direct-bond facts produced by a successful direct-bond operation.
    DirectBond(DirectBondOperationOutcome),
    /// Identity allocated by a committed generic atom creation.
    AtomCreated(AtomCreatedOutcome),
    /// Identity allocated by a committed generic bond creation.
    BondCreated(BondCreatedOutcome),
    /// Explicit-hydrogen facts produced by a successful materialization operation.
    MoleculeHydrogensMaterialized(DocumentMoleculeHydrogenMaterializationResultV1),
    /// Typed compact-group facts produced by a successful materialization operation.
    CompactGroupMaterialized(DocumentCompactGroupMaterializationResultV1),
    /// Identity facts produced by a successful complete molecule insertion.
    MoleculeInserted(MoleculeInsertedOutcome),
    /// Source-ordered identity facts produced by a successful interchange batch insertion.
    InterchangeRecordBatchInserted(InterchangeRecordBatchInsertedOutcome),
    /// Catalog placement facts produced by a successful catalog operation.
    CatalogMoleculePlacement(CatalogMoleculePlacementOutcome),
    /// Presentation-root facts produced by a successful semantic authoring operation.
    CreatedPresentationRoot(CreatedPresentationRootOutcome),
    /// Reaction identity allocated by a successful generic reaction creation.
    ReactionCreated(ReactionCreatedOutcome),
    /// Reaction identity retained by a successful generic membership replacement.
    ReactionMembershipReplaced(ReactionMembershipReplacedOutcome),
    /// Reaction identity removed by a successful generic definition deletion.
    ReactionDefinitionDeleted(ReactionDefinitionDeletedOutcome),
}

/// Complete semantic request for one atom authoring operation.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateAtom {
    molecule: DocumentObjectIdV1,
    element: String,
    position: Point3V1,
}

impl CreateAtom {
    /// Request a new atom at a finite document point in the selected molecule.
    ///
    /// The session resolves the molecule and validates the element during preparation.
    #[must_use]
    pub const fn new(molecule: DocumentObjectIdV1, element: String, position: Point3V1) -> Self {
        Self {
            molecule,
            element,
            position,
        }
    }
    /// Return the durable selector of the molecule receiving the atom.
    #[must_use]
    pub const fn molecule(&self) -> &DocumentObjectIdV1 {
        &self.molecule
    }
    /// Return the requested element spelling before document admission.
    #[must_use]
    pub fn element(&self) -> &str {
        &self.element
    }
    /// Return the proposed atom position in document coordinates.
    #[must_use]
    pub const fn position(&self) -> Point3V1 {
        self.position
    }
}

/// Complete semantic request for one bond authoring operation.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateBond {
    start_atom: DocumentObjectIdV1,
    end_atom: DocumentObjectIdV1,
    presentation: DocumentBondPresentationV1,
}

impl CreateBond {
    /// Request an authored bond between two existing atom objects.
    ///
    /// Preparation checks that the endpoints belong to one molecule and can be
    /// connected by a new bond.
    #[must_use]
    pub const fn new(
        start_atom: DocumentObjectIdV1,
        end_atom: DocumentObjectIdV1,
        presentation: DocumentBondPresentationV1,
    ) -> Self {
        Self {
            start_atom,
            end_atom,
            presentation,
        }
    }
    /// Return the durable selector of the directed start atom.
    #[must_use]
    pub const fn start_atom(&self) -> &DocumentObjectIdV1 {
        &self.start_atom
    }
    /// Return the durable selector of the directed end atom.
    #[must_use]
    pub const fn end_atom(&self) -> &DocumentObjectIdV1 {
        &self.end_atom
    }
    /// Return the requested order and drawing style for the bond.
    #[must_use]
    pub const fn presentation(&self) -> DocumentBondPresentationV1 {
        self.presentation
    }
}

/// Durable atom identity that becomes authoritative only after generic commit.
#[derive(Clone, Debug, PartialEq)]
pub struct AtomCreatedOutcome {
    atom_identifier: PersistentId,
}
impl AtomCreatedOutcome {
    pub(crate) const fn new(atom_identifier: PersistentId) -> Self {
        Self { atom_identifier }
    }
    /// Return the new atom's persistent CDML identifier.
    #[must_use]
    pub const fn atom_identifier(&self) -> &PersistentId {
        &self.atom_identifier
    }
}

/// Durable bond identity that becomes authoritative only after generic commit.
#[derive(Clone, Debug, PartialEq)]
pub struct BondCreatedOutcome {
    bond_identifier: PersistentId,
}
impl BondCreatedOutcome {
    pub(crate) const fn new(bond_identifier: PersistentId) -> Self {
        Self { bond_identifier }
    }
    /// Return the new bond's persistent CDML identifier.
    #[must_use]
    pub const fn bond_identifier(&self) -> &PersistentId {
        &self.bond_identifier
    }
}

/// Durable identifiers created by one committed complete molecule insertion.
#[derive(Clone, Debug, PartialEq)]
pub struct MoleculeInsertedOutcome {
    molecule_identifier: PersistentId,
    atom_identifiers: Vec<PersistentId>,
    bond_identifiers: Vec<PersistentId>,
}

impl MoleculeInsertedOutcome {
    pub(crate) fn new(
        molecule_identifier: PersistentId,
        atom_identifiers: Vec<PersistentId>,
        bond_identifiers: Vec<PersistentId>,
    ) -> Self {
        Self {
            molecule_identifier,
            atom_identifiers,
            bond_identifiers,
        }
    }

    /// Return the persistent CDML identifier of the inserted molecule root.
    #[must_use]
    pub const fn molecule_identifier(&self) -> &PersistentId {
        &self.molecule_identifier
    }

    /// Return the persistent CDML identifiers assigned to the inserted atoms.
    #[must_use]
    pub fn atom_identifiers(&self) -> &[PersistentId] {
        &self.atom_identifiers
    }

    /// Return the persistent CDML identifiers assigned to the inserted bonds.
    #[must_use]
    pub fn bond_identifiers(&self) -> &[PersistentId] {
        &self.bond_identifiers
    }
}

/// Source-ordered committed outcomes for one atomic interchange batch.
#[derive(Clone, Debug, PartialEq)]
pub struct InterchangeRecordBatchInsertedOutcome {
    records: Vec<MoleculeInsertedOutcome>,
}

impl InterchangeRecordBatchInsertedOutcome {
    pub(crate) fn new(records: Vec<MoleculeInsertedOutcome>) -> Self {
        Self { records }
    }

    /// Return one molecule outcome for each imported record, in input order.
    #[must_use]
    pub fn records(&self) -> &[MoleculeInsertedOutcome] {
        &self.records
    }
}

/// Durable reaction identity that becomes authoritative only after generic commit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReactionCreatedOutcome {
    reaction_document_object_id: DocumentObjectIdV1,
}

impl ReactionCreatedOutcome {
    pub(crate) const fn new(reaction_document_object_id: DocumentObjectIdV1) -> Self {
        Self {
            reaction_document_object_id,
        }
    }

    /// Return the durable object identity of the newly authored reaction definition.
    #[must_use]
    pub const fn reaction_document_object_id(&self) -> &DocumentObjectIdV1 {
        &self.reaction_document_object_id
    }
}

/// Durable reaction identity whose members were replaced by generic commit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReactionMembershipReplacedOutcome {
    reaction_document_object_id: DocumentObjectIdV1,
}

impl ReactionMembershipReplacedOutcome {
    pub(crate) const fn new(reaction_document_object_id: DocumentObjectIdV1) -> Self {
        Self {
            reaction_document_object_id,
        }
    }

    /// Return the reaction identity that remains addressable after replacement.
    #[must_use]
    pub const fn reaction_document_object_id(&self) -> &DocumentObjectIdV1 {
        &self.reaction_document_object_id
    }
}

/// Durable reaction identity whose definition was removed by generic commit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReactionDefinitionDeletedOutcome {
    reaction_document_object_id: DocumentObjectIdV1,
}

impl ReactionDefinitionDeletedOutcome {
    pub(crate) const fn new(reaction_document_object_id: DocumentObjectIdV1) -> Self {
        Self {
            reaction_document_object_id,
        }
    }

    /// Return the previous identity of the deleted definition for selection cleanup.
    #[must_use]
    pub const fn reaction_document_object_id(&self) -> &DocumentObjectIdV1 {
        &self.reaction_document_object_id
    }
}

/// Private reaction facts supplied to generic transition staging.
///
/// The session owns the complete staging envelope because it also carries
/// session-private deferred effects. This narrow operation-owned value carries
/// only the reaction fact that becomes public after generic redemption.
#[derive(Debug)]
pub(crate) enum ReactionOperationOutcomeStaging {
    Created(DocumentObjectIdV1),
    MembershipReplaced(DocumentObjectIdV1),
    DefinitionDeleted(DocumentObjectIdV1),
}

/// Closed semantic class for a newly committed presentation root.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CreatedPresentationRootKind {
    /// A straight arrow with explicit endpoint heads.
    StraightNormalArrow,
    /// A straight arrow with the standard equilibrium heads.
    StraightEquilibriumArrow,
    /// A Plus using the document drawing standard.
    Plus,
    /// A curved arrow with a terminal head.
    CurvedTerminalArrow,
    /// A curved arrow with equilibrium heads.
    CurvedEquilibriumArrow,
    /// A polygon or polyline drawn from an ordered path.
    Path,
    /// A line or bounded shape drawn from two points.
    Vector,
}

/// Durable presentation selector that becomes authoritative only after commit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreatedPresentationRootOutcome {
    root: crate::PresentationRootSelectorV1,
    kind: CreatedPresentationRootKind,
}

impl CreatedPresentationRootOutcome {
    pub(crate) const fn new(
        root: crate::PresentationRootSelectorV1,
        kind: CreatedPresentationRootKind,
    ) -> Self {
        Self { root, kind }
    }

    /// Return the exact-kind selector for the persisted presentation root.
    #[must_use]
    pub const fn root(&self) -> &crate::PresentationRootSelectorV1 {
        &self.root
    }

    /// Return the authoring family that produced the persisted root.
    #[must_use]
    pub const fn kind(&self) -> CreatedPresentationRootKind {
        self.kind
    }
}

/// Stable catalog key preserved as semantic user intent.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogPlacementKey(String);

impl CatalogPlacementKey {
    /// Retain the original spelling of the catalog key.
    ///
    /// # Errors
    ///
    /// Returns `InvalidCatalogPlacement` if the key is empty or whitespace-only.
    pub fn new(value: String) -> Result<Self, SessionOperationError> {
        if value.trim().is_empty() {
            return Err(SessionOperationError::InvalidCatalogPlacement(
                "catalog key must be nonempty".to_owned(),
            ));
        }
        Ok(Self(value))
    }

    /// Borrow the catalog key with its original spelling intact.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Closed catalog content lowered by the document session.
#[derive(Clone, Debug, PartialEq)]
pub enum CatalogMoleculePlacementContent {
    /// Complete validated molecule insertion content from a catalog entry.
    Molecule(MoleculeInsertionV1),
    /// A standalone D-glucose recipe lowered to Haworth molecule content.
    StandaloneHaworth(StandaloneDGlucoseHaworthRecipeV1),
}

/// Semantic intent to place one closed catalog entry at one finite anchor.
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogMoleculePlacement {
    catalog_key: CatalogPlacementKey,
    anchor: super::super::PresentationGesturePoint2V1,
    content: CatalogMoleculePlacementContent,
}

impl CatalogMoleculePlacement {
    /// Combine a catalog key, document placement point, and closed molecule content.
    #[must_use]
    pub const fn new(
        catalog_key: CatalogPlacementKey,
        anchor: super::super::PresentationGesturePoint2V1,
        content: CatalogMoleculePlacementContent,
    ) -> Self {
        Self {
            catalog_key,
            anchor,
            content,
        }
    }

    /// Return the key naming the chosen catalog entry.
    #[must_use]
    pub const fn catalog_key(&self) -> &CatalogPlacementKey {
        &self.catalog_key
    }
    /// Return the requested placement in document coordinates.
    #[must_use]
    pub const fn anchor(&self) -> super::super::PresentationGesturePoint2V1 {
        self.anchor
    }
    /// Borrow the catalog content that the session will lower.
    #[must_use]
    pub const fn content(&self) -> &CatalogMoleculePlacementContent {
        &self.content
    }
}

/// Authoritative catalog facts returned only after generic commit.
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogMoleculePlacementOutcome {
    catalog_key: CatalogPlacementKey,
    anchor: super::super::PresentationGesturePoint2V1,
    root_identifier: PersistentId,
}

impl CatalogMoleculePlacementOutcome {
    pub(crate) fn new(
        catalog_key: CatalogPlacementKey,
        anchor: super::super::PresentationGesturePoint2V1,
        root_identifier: PersistentId,
    ) -> Self {
        Self {
            catalog_key,
            anchor,
            root_identifier,
        }
    }
    /// Return the catalog key preserved by the committed placement.
    #[must_use]
    pub const fn catalog_key(&self) -> &CatalogPlacementKey {
        &self.catalog_key
    }
    /// Return the resolved document anchor recorded by the placement.
    #[must_use]
    pub const fn anchor(&self) -> super::super::PresentationGesturePoint2V1 {
        self.anchor
    }
    /// Return the persistent CDML identifier of the committed molecule root.
    #[must_use]
    pub const fn root_identifier(&self) -> &PersistentId {
        &self.root_identifier
    }
}

/// Authoritative facts from one committed direct-bond operation.
#[derive(Clone, Debug, PartialEq)]
pub struct DirectBondOperationOutcome {
    bond_document_object_id: DocumentObjectIdV1,
    end_atom_document_object_id: DocumentObjectIdV1,
    second_created_atom_document_object_id: Option<DocumentObjectIdV1>,
    created_new_atom: bool,
    created_new_molecule: bool,
}

impl DirectBondOperationOutcome {
    pub(crate) fn new(
        bond_document_object_id: DocumentObjectIdV1,
        end_atom_document_object_id: DocumentObjectIdV1,
        second_created_atom_document_object_id: Option<DocumentObjectIdV1>,
        created_new_atom: bool,
        created_new_molecule: bool,
    ) -> Self {
        Self {
            bond_document_object_id,
            end_atom_document_object_id,
            second_created_atom_document_object_id,
            created_new_atom,
            created_new_molecule,
        }
    }

    /// Return the durable document identity of the committed bond.
    #[must_use]
    pub const fn bond_document_object_id(&self) -> &DocumentObjectIdV1 {
        &self.bond_document_object_id
    }
    /// Return the durable identity of the resolved end atom, whether reused or created.
    #[must_use]
    pub const fn end_atom_document_object_id(&self) -> &DocumentObjectIdV1 {
        &self.end_atom_document_object_id
    }
    /// Return the additional atom identity when both endpoints were newly created.
    #[must_use]
    pub fn second_created_atom_document_object_id(&self) -> Option<&DocumentObjectIdV1> {
        self.second_created_atom_document_object_id.as_ref()
    }
    /// Report whether authoring the bond created any new atoms.
    #[must_use]
    pub const fn created_new_atom(&self) -> bool {
        self.created_new_atom
    }
    /// Report whether authoring the bond created a new molecule root.
    #[must_use]
    pub const fn created_new_molecule(&self) -> bool {
        self.created_new_molecule
    }
}

/// Semantic direct-bond request accepted by the generic session operation protocol.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateDirectBond {
    fence: DocumentFenceV1,
    start: DirectBondEndpointIntent,
    end: DirectBondEndpointIntent,
    presentation: DocumentBondPresentationV1,
    new_atom_element: String,
    snap: DirectBondSnapPolicyV1,
}

impl CreateDirectBond {
    /// Assemble a fenced direct-bond intent for document-owned endpoint resolution.
    ///
    /// # Errors
    ///
    /// Returns `InvalidEndpointInput` if the spelling for newly created atoms is blank.
    pub fn new(
        fence: DocumentFenceV1,
        start: DirectBondEndpointIntent,
        end: DirectBondEndpointIntent,
        presentation: DocumentBondPresentationV1,
        new_atom_element: String,
        snap: DirectBondSnapPolicyV1,
    ) -> Result<Self, DirectBondAdmissionRefusalV1> {
        if new_atom_element.trim().is_empty() {
            return Err(DirectBondAdmissionRefusalV1::InvalidEndpointInput);
        }
        Ok(Self {
            fence,
            start,
            end,
            presentation,
            new_atom_element,
            snap,
        })
    }

    /// Return the revision and digest to which the endpoint intent is bound.
    #[must_use]
    pub const fn fence(&self) -> DocumentFenceV1 {
        self.fence
    }
    /// Borrow the start endpoint intent before the session resolves it.
    #[must_use]
    pub const fn start(&self) -> &DirectBondEndpointIntent {
        &self.start
    }
    /// Borrow the end endpoint intent before the session resolves it.
    #[must_use]
    pub const fn end(&self) -> &DirectBondEndpointIntent {
        &self.end
    }
    /// Return the requested order and presentation for the new bond.
    #[must_use]
    pub const fn presentation(&self) -> DocumentBondPresentationV1 {
        self.presentation
    }
    /// Return the element spelling for any atom created to realize the endpoints.
    #[must_use]
    pub fn new_atom_element(&self) -> &str {
        &self.new_atom_element
    }
    /// Return the policy used to snap newly authored endpoint geometry.
    #[must_use]
    pub const fn snap(&self) -> DirectBondSnapPolicyV1 {
        self.snap
    }
}
