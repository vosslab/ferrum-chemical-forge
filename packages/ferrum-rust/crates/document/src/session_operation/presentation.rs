/// Closed semantic request for one direct-root presentation record.
///
/// The document session allocates the durable identity and admits the candidate
/// through the generic transition lifecycle. Callers provide only the authored
/// geometry and closed presentation semantics.
#[derive(Clone, Debug, PartialEq)]
pub enum CreatePresentationRootV1 {
    /// Create a straight arrow with explicit endpoint heads.
    StraightNormalArrow {
        /// Start position in document coordinates.
        start: crate::PresentationGesturePoint2V1,
        /// End position in document coordinates.
        end: crate::PresentationGesturePoint2V1,
        /// Head choices for the start and end.
        style: crate::ArrowGestureStyleV1,
    },
    /// Create a straight arrow with the standard equilibrium heads.
    StraightEquilibriumArrow {
        /// Start of the equilibrium axis in document coordinates.
        start: crate::PresentationGesturePoint2V1,
        /// End of the equilibrium axis in document coordinates.
        end: crate::PresentationGesturePoint2V1,
    },
    /// Create a Plus using the current document drawing standard.
    StandardPlus {
        /// Center of the Plus in document coordinates.
        anchor: crate::PresentationGesturePoint2V1,
    },
}

impl CreatePresentationRootV1 {
    /// Request a straight arrow with the supplied endpoints and head choices.
    #[must_use]
    pub const fn straight_normal_arrow(
        start: crate::PresentationGesturePoint2V1,
        end: crate::PresentationGesturePoint2V1,
        style: crate::ArrowGestureStyleV1,
    ) -> Self {
        Self::StraightNormalArrow { start, end, style }
    }

    /// Request a straight equilibrium arrow over the supplied axis.
    #[must_use]
    pub const fn straight_equilibrium_arrow(
        start: crate::PresentationGesturePoint2V1,
        end: crate::PresentationGesturePoint2V1,
    ) -> Self {
        Self::StraightEquilibriumArrow { start, end }
    }

    /// Request a drawing-standard Plus centered at the anchor.
    #[must_use]
    pub const fn standard_plus(anchor: crate::PresentationGesturePoint2V1) -> Self {
        Self::StandardPlus { anchor }
    }
}

/// Semantic request for one curved arrow with a terminal head.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateCurvedTerminalArrowV1 {
    kind: crate::CurvedTerminalArrowKindV1,
    start: crate::PresentationGesturePoint2V1,
    control: crate::PresentationGesturePoint2V1,
    end: crate::PresentationGesturePoint2V1,
}

impl CreateCurvedTerminalArrowV1 {
    /// Request a terminal arrow using an ordered start, control point, and end.
    #[must_use]
    pub const fn new(
        kind: crate::CurvedTerminalArrowKindV1,
        start: crate::PresentationGesturePoint2V1,
        control: crate::PresentationGesturePoint2V1,
        end: crate::PresentationGesturePoint2V1,
    ) -> Self {
        Self {
            kind,
            start,
            control,
            end,
        }
    }

    /// Return the requested terminal head kind.
    #[must_use]
    pub const fn kind(&self) -> crate::CurvedTerminalArrowKindV1 {
        self.kind
    }
    /// Return the curve start in document coordinates.
    #[must_use]
    pub const fn start(&self) -> crate::PresentationGesturePoint2V1 {
        self.start
    }
    /// Return the curve control point in document coordinates.
    #[must_use]
    pub const fn control(&self) -> crate::PresentationGesturePoint2V1 {
        self.control
    }
    /// Return the curve end and terminal head position in document coordinates.
    #[must_use]
    pub const fn end(&self) -> crate::PresentationGesturePoint2V1 {
        self.end
    }
}

/// Semantic request for one curved equilibrium arrow with a three-point axis.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateCurvedEquilibriumArrowV1 {
    start: crate::PresentationGesturePoint2V1,
    control: crate::PresentationGesturePoint2V1,
    end: crate::PresentationGesturePoint2V1,
}

impl CreateCurvedEquilibriumArrowV1 {
    /// Request an equilibrium arrow over the curve defined by the three document points.
    #[must_use]
    pub const fn new(
        start: crate::PresentationGesturePoint2V1,
        control: crate::PresentationGesturePoint2V1,
        end: crate::PresentationGesturePoint2V1,
    ) -> Self {
        Self {
            start,
            control,
            end,
        }
    }
    /// Return the curve start in document coordinates.
    #[must_use]
    pub const fn start(&self) -> crate::PresentationGesturePoint2V1 {
        self.start
    }
    /// Return the curve control point in document coordinates.
    #[must_use]
    pub const fn control(&self) -> crate::PresentationGesturePoint2V1 {
        self.control
    }
    /// Return the curve end in document coordinates.
    #[must_use]
    pub const fn end(&self) -> crate::PresentationGesturePoint2V1 {
        self.end
    }
}

/// Semantic request for one persistent polyline or polygon.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatePresentationPathV1 {
    path: crate::PresentationPathGestureV1,
    appearance: crate::PresentationAppearanceV1,
}

impl CreatePresentationPathV1 {
    /// Combine a validated path with its stroke and optional polygon fill.
    #[must_use]
    pub const fn new(
        path: crate::PresentationPathGestureV1,
        appearance: crate::PresentationAppearanceV1,
    ) -> Self {
        Self { path, appearance }
    }
    /// Borrow the path kind and ordered document points.
    #[must_use]
    pub const fn path(&self) -> &crate::PresentationPathGestureV1 {
        &self.path
    }
    /// Borrow the requested stroke and fill appearance.
    #[must_use]
    pub const fn appearance(&self) -> &crate::PresentationAppearanceV1 {
        &self.appearance
    }
}

/// Semantic request for one two-point line or geometric shape.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatePresentationVectorV1 {
    kind: crate::PresentationVectorCreateKindV1,
    start: crate::PresentationGesturePoint2V1,
    end: crate::PresentationGesturePoint2V1,
    appearance: crate::PresentationAppearanceV1,
}

impl CreatePresentationVectorV1 {
    /// Request a vector root with two document points and a specified appearance.
    #[must_use]
    pub const fn new(
        kind: crate::PresentationVectorCreateKindV1,
        start: crate::PresentationGesturePoint2V1,
        end: crate::PresentationGesturePoint2V1,
        appearance: crate::PresentationAppearanceV1,
    ) -> Self {
        Self {
            kind,
            start,
            end,
            appearance,
        }
    }
    /// Return the family that interprets the two points as a line or shape.
    #[must_use]
    pub const fn kind(&self) -> crate::PresentationVectorCreateKindV1 {
        self.kind
    }
    /// Return the first endpoint or shape corner in document coordinates.
    #[must_use]
    pub const fn start(&self) -> crate::PresentationGesturePoint2V1 {
        self.start
    }
    /// Return the second endpoint or opposite corner in document coordinates.
    #[must_use]
    pub const fn end(&self) -> crate::PresentationGesturePoint2V1 {
        self.end
    }
    /// Borrow the stroke and optional shape fill appearance.
    #[must_use]
    pub const fn appearance(&self) -> &crate::PresentationAppearanceV1 {
        &self.appearance
    }
}
