//! Context-qualified CDML record classifications.

/// Every CDML record class assigned a typed representation by the context table.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TypedClass {
    /// The root element of a retained CDML document.
    Cdml,
    /// Document information containing provenance and notes.
    Info,
    /// The authoring application's name and optional version under document information.
    AuthorProgram,
    /// Author text under document information.
    Author,
    /// Free-form note text under document information.
    Note,
    /// The document-level metadata container.
    Metadata,
    /// A document reference recorded as the `href` of a metadata `doc` child.
    MetadataDocument,
    /// Document-wide drawing defaults for geometry, text, and paper.
    Standard,
    /// Bond dimensions and spacing defaults under the drawing standard.
    StandardBond,
    /// Arrow length defaults under the drawing standard.
    StandardArrow,
    /// Atom display defaults under the drawing standard.
    StandardAtom,
    /// Persisted page settings, including paper type, orientation, and crop.
    Paper,
    /// The retained document viewport record.
    Viewport,
    /// A direct-root molecule and its typed structural records.
    Molecule,
    /// A drawn arrow at the document root.
    CanvasArrow,
    /// A drawn Plus at the document root.
    CanvasPlus,
    /// A standalone Text object at the document root.
    CanvasText,
    /// A document-level rectangle stored with bounds attributes.
    Rectangle,
    /// A document-level square stored with bounds attributes.
    Square,
    /// A document-level oval stored with bounds attributes.
    Oval,
    /// A document-level circle stored with bounds attributes.
    Circle,
    /// A closed document-level shape stored as ordered points.
    Polygon,
    /// A document-level polyline. Its attributes can identify wavy and bracket styles.
    Polyline,
    /// A direct reaction definition containing references to its document roots.
    Reaction,
    /// A reaction member reference to a reactant molecule.
    ReactionReactant,
    /// A reaction member reference to a product molecule.
    ReactionProduct,
    /// A reaction member reference to a drawn arrow.
    ReactionArrow,
    /// A reaction member reference to standalone condition text.
    ReactionCondition,
    /// A reaction member reference to a drawn Plus.
    ReactionPlus,
    /// A document-level external-data record.
    ExternalData,
    /// A molecule-local atom carrying element, geometry, and optional annotations.
    Atom,
    /// A catalog-backed compact group carrying one anchor and attachment metadata.
    CompactGroup,
    /// A molecule-local legacy group class recognized for rejection during projection.
    Group,
    /// Text stored within a molecule.
    MoleculeText,
    /// A molecule-local query record.
    Query,
    /// A molecule-local bond with source references to its endpoints.
    Bond,
    /// Molecule template metadata identifying attachment atoms or bonds.
    Template,
    /// A named or typed molecule fragment with member references.
    Fragment,
    /// Molecule-local metadata for the retained display form.
    DisplayForm,
    /// A molecule-local user-data record.
    UserData,
    /// Text giving the name of a retained molecule fragment.
    FragmentName,
    /// A reference identifying a bond in a molecule fragment.
    FragmentBond,
    /// A reference identifying a vertex in a molecule fragment.
    FragmentVertex,
    /// A named property of a molecule fragment.
    FragmentProperty,
    /// A coordinate record shared by supported atom, group, and presentation parents.
    Point,
    /// A font override shared by supported text-bearing records.
    Font,
    /// Formatted character data for an atom or Text record.
    FormattedText,
    /// A molecule-local atom annotation with its own type and position.
    Mark,
}

impl TypedClass {
    /// Return the context-qualified stable class name used in diagnostics.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Cdml => "cdml",
            Self::Info => "cdml/info",
            Self::AuthorProgram => "info/author_program",
            Self::Author => "info/author",
            Self::Note => "info/note",
            Self::Metadata => "cdml/metadata",
            Self::MetadataDocument => "metadata/doc",
            Self::Standard => "cdml/standard",
            Self::StandardBond => "standard/bond",
            Self::StandardArrow => "standard/arrow",
            Self::StandardAtom => "standard/atom",
            Self::Paper => "cdml/paper",
            Self::Viewport => "cdml/viewport",
            Self::Molecule => "cdml/molecule",
            Self::CanvasArrow => "cdml/arrow",
            Self::CanvasPlus => "cdml/plus",
            Self::CanvasText => "cdml/text",
            Self::Rectangle => "cdml/rect",
            Self::Square => "cdml/square",
            Self::Oval => "cdml/oval",
            Self::Circle => "cdml/circle",
            Self::Polygon => "cdml/polygon",
            Self::Polyline => "cdml/polyline",
            Self::Reaction => "cdml/reaction",
            Self::ReactionReactant => "reaction/reactant",
            Self::ReactionProduct => "reaction/product",
            Self::ReactionArrow => "reaction/arrow",
            Self::ReactionCondition => "reaction/condition",
            Self::ReactionPlus => "reaction/plus",
            Self::ExternalData => "cdml/external-data",
            Self::Atom => "molecule/atom",
            Self::CompactGroup => "molecule/compact-group",
            Self::Group => "molecule/group",
            Self::MoleculeText => "molecule/text",
            Self::Query => "molecule/query",
            Self::Bond => "molecule/bond",
            Self::Template => "molecule/template",
            Self::Fragment => "molecule/fragment",
            Self::DisplayForm => "molecule/display-form",
            Self::UserData => "molecule/user-data",
            Self::FragmentName => "fragment/name",
            Self::FragmentBond => "fragment/bond",
            Self::FragmentVertex => "fragment/vertex",
            Self::FragmentProperty => "fragment/property",
            Self::Point => "shared/point",
            Self::Font => "shared/font",
            Self::FormattedText => "shared/ftext",
            Self::Mark => "atom/mark",
        }
    }
}
