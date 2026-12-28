//! Toolkit-neutral, fully laid-out glyph measurement for render-plan generation.

use ferrum_geometry::Vector2;

use crate::atom_bond::AtomLabelRunRole;
use crate::glyph_outline_support::GlyphOutlineSupport;
use crate::{
    AtomLabelFacts, AtomLabelFontProfile, PositiveFinite, RenderError, RenderPoint, TextRun,
    TextScript, VerifiedMoleculeLabelGlyphMetrics,
};

/// Position occupied by hydrogen ink relative to the structural element.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HydrogenLabelSide {
    /// Put hydrogen ink to the right of the structural element.
    Right,
    /// Put hydrogen ink to the left of the structural element.
    Left,
    /// Center the hydrogen above the structural element.
    Above,
    /// Center the hydrogen below the structural element.
    Below,
}

/// Finite visible-ink extents relative to a label-local origin.
///
/// Atom-label layout receipts remain crate-private. This immutable bounds DTO
/// stays public because document-render consumes compact-group hit bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlyphBounds {
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
}

impl GlyphBounds {
    /// Construct finite, nonempty visible-ink bounds.
    pub fn new(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Result<Self, RenderError> {
        if !min_x.is_finite() || !min_y.is_finite() || !max_x.is_finite() || !max_y.is_finite() {
            return Err(RenderError::InvalidRequest(
                "glyph bounds must be finite".to_owned(),
            ));
        }
        if min_x >= max_x || min_y >= max_y {
            return Err(RenderError::InvalidRequest(
                "glyph bounds must be nonempty".to_owned(),
            ));
        }
        Ok(Self {
            min_x,
            min_y,
            max_x,
            max_y,
        })
    }

    /// Return the left extent relative to the label origin.
    #[must_use]
    pub const fn min_x(self) -> f64 {
        self.min_x
    }
    /// Return the lower extent relative to the label origin.
    #[must_use]
    pub const fn min_y(self) -> f64 {
        self.min_y
    }
    /// Return the right extent relative to the label origin.
    #[must_use]
    pub const fn max_x(self) -> f64 {
        self.max_x
    }
    /// Return the upper extent relative to the label origin.
    #[must_use]
    pub const fn max_y(self) -> f64 {
        self.max_y
    }

    /// Canonicalize a verified core outline as symmetric bounds at the origin.
    ///
    /// The caller must first prove that the underlying glyph placement is the
    /// exact Atkinson Hyperlegible Next-centered placement. This representation removes only the
    /// final floating-point addition residual from an otherwise centered
    /// outline; it never makes an arbitrary translated outline valid.
    pub(crate) fn canonical_centered_at_origin(self) -> Result<Self, RenderError> {
        let half_width = (self.max_x - self.min_x) / 2.0;
        let half_height = (self.max_y - self.min_y) / 2.0;
        Self::new(-half_width, -half_height, half_width, half_height)
    }
}

/// Atom-label geometry that attaches bonds to the structural element run.
///
/// The source atom identity, rather than a later bond lowerer, determines the
/// core run.  This keeps alignment valid for labels with hydrogens and charge
/// annotations whose total advance is intentionally asymmetric.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct AtomLabelAttachmentGeometry {
    core_element_ink_bounds: GlyphBounds,
    core_element_ink_center: RenderPoint,
}

impl AtomLabelAttachmentGeometry {
    /// Construct verified core-element ink geometry.
    pub(crate) fn new(core_element_ink_bounds: GlyphBounds) -> Result<Self, RenderError> {
        let calculated_center = RenderPoint::new(
            (core_element_ink_bounds.min_x() + core_element_ink_bounds.max_x()) / 2.0,
            (core_element_ink_bounds.min_y() + core_element_ink_bounds.max_y()) / 2.0,
        )?;
        if calculated_center.x() != 0.0 || calculated_center.y() != 0.0 {
            return Err(RenderError::InvalidRequest(
                "atom-label core element ink must be centered at the local atom origin".to_owned(),
            ));
        }
        Ok(Self {
            core_element_ink_bounds,
            core_element_ink_center: RenderPoint::new(0.0, 0.0)?,
        })
    }
    /// Return the exact structural-element ink rectangle.
    #[must_use]
    pub(crate) const fn core_element_ink_bounds(self) -> GlyphBounds {
        self.core_element_ink_bounds
    }

    /// Return the exact structural-element ink center.
    #[must_use]
    pub(crate) const fn core_element_ink_center(self) -> RenderPoint {
        self.core_element_ink_center
    }
}

/// Final bond-ink corridor that must remain clear of non-core label ink.
///
/// Coordinates are atom-local. The transverse interval contains the complete
/// terminal footprint, while `decoration_clearance` expands label rectangles
/// exactly as final admission does. The axial ray begins after the structural
/// core outline and its optical gap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct AtomLabelAttachmentCorridor {
    direction: Vector2,
    transverse_minimum: f64,
    transverse_maximum: f64,
    optical_gap: PositiveFinite,
    decoration_clearance: PositiveFinite,
}

impl AtomLabelAttachmentCorridor {
    pub(crate) fn new(
        direction: Vector2,
        transverse_minimum: f64,
        transverse_maximum: f64,
        optical_gap: PositiveFinite,
        decoration_clearance: PositiveFinite,
    ) -> Result<Self, RenderError> {
        let length = direction.length();
        if !length.is_finite()
            || (length - 1.0).abs() > 1.0e-12
            || !transverse_minimum.is_finite()
            || !transverse_maximum.is_finite()
            || transverse_minimum > transverse_maximum
        {
            return Err(RenderError::InvalidRequest(
                "atom-label attachment corridor must be finite, normalized, and ordered".to_owned(),
            ));
        }
        Ok(Self {
            direction,
            transverse_minimum,
            transverse_maximum,
            optical_gap,
            decoration_clearance,
        })
    }

    pub(crate) fn approach(self, side: HydrogenLabelSide) -> f64 {
        match side {
            HydrogenLabelSide::Right => self.direction.x(),
            HydrogenLabelSide::Left => -self.direction.x(),
            HydrogenLabelSide::Above => -self.direction.y(),
            HydrogenLabelSide::Below => self.direction.y(),
        }
    }

    fn intersects(self, bounds: GlyphBounds, core_outline_support: &GlyphOutlineSupport) -> bool {
        let (axial_minimum, axial_maximum) =
            project_bounds_with_clearance(bounds, self.direction, self.decoration_clearance);
        let perpendicular = self.direction.perpendicular_left();
        let (transverse_minimum, transverse_maximum) =
            project_bounds_with_clearance(bounds, perpendicular, self.decoration_clearance);
        let axial_start =
            core_outline_support.directional_extent(self.direction) + self.optical_gap.get();
        axial_maximum >= axial_start
            && axial_minimum.is_finite()
            && transverse_maximum >= self.transverse_minimum
            && transverse_minimum <= self.transverse_maximum
    }

    fn transverse_clearance_distance(
        self,
        bounds: GlyphBounds,
        movement: Vector2,
        separation: PositiveFinite,
    ) -> Option<f64> {
        // A bond occupies a ray. Ink already behind the atom that moves
        // farther away cannot collide with that ray's forward stroke.
        if movement.dot(self.direction) <= 0.0 {
            let (_, far) =
                project_bounds_with_clearance(bounds, self.direction, self.decoration_clearance);
            if far <= 0.0 {
                return None;
            }
        }
        let perpendicular = self.direction.perpendicular_left();
        let coefficient = movement.dot(perpendicular);
        if coefficient.abs() <= 1.0e-12 {
            return None;
        }
        let (minimum, maximum) =
            project_bounds_with_clearance(bounds, perpendicular, self.decoration_clearance);
        let distance = if coefficient > 0.0 {
            (self.transverse_maximum + separation.get() - minimum) / coefficient
        } else {
            (maximum - self.transverse_minimum + separation.get()) / -coefficient
        };
        distance.is_finite().then_some(distance.max(0.0))
    }
}

fn project_bounds_with_clearance(
    bounds: GlyphBounds,
    axis: Vector2,
    clearance: PositiveFinite,
) -> (f64, f64) {
    let (minimum, maximum) = project_bounds(bounds, axis);
    let projected_clearance = clearance.get() * (axis.x().abs() + axis.y().abs());
    (minimum - projected_clearance, maximum + projected_clearance)
}

fn project_bounds(bounds: GlyphBounds, axis: Vector2) -> (f64, f64) {
    let corners = [
        (bounds.min_x(), bounds.min_y()),
        (bounds.max_x(), bounds.min_y()),
        (bounds.max_x(), bounds.max_y()),
        (bounds.min_x(), bounds.max_y()),
    ];
    corners.iter().fold(
        (f64::INFINITY, f64::NEG_INFINITY),
        |(minimum, maximum), (x, y)| {
            let projection = x * axis.x() + y * axis.y();
            (minimum.min(projection), maximum.max(projection))
        },
    )
}

/// Fully placed semantic runs and the bounds of those exact runs.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LaidOutAtomLabel {
    runs: Vec<TextRun>,
    bounds: GlyphBounds,
    attachment: AtomLabelAttachmentGeometry,
    core_outline_support: GlyphOutlineSupport,
    core_element_run_index: u32,
    run_roles: Vec<AtomLabelRunRole>,
    non_core_run_ink_bounds: Vec<GlyphBounds>,
}

impl LaidOutAtomLabel {
    /// Construct a nonempty, fully positioned label and its clipping bounds.
    pub(crate) fn new(
        runs: Vec<TextRun>,
        bounds: GlyphBounds,
        attachment: AtomLabelAttachmentGeometry,
        core_outline_support: GlyphOutlineSupport,
        core_element_run_index: u32,
        run_roles: Vec<AtomLabelRunRole>,
        non_core_run_ink_bounds: Vec<GlyphBounds>,
    ) -> Result<Self, RenderError> {
        if runs.is_empty() {
            return Err(RenderError::InvalidRequest(
                "laid-out atom label requires at least one run".to_owned(),
            ));
        }
        if run_roles.len() != runs.len() {
            return Err(RenderError::InvalidRequest(
                "atom-label run roles must match the exact laid-out runs".to_owned(),
            ));
        }
        let center = attachment.core_element_ink_center();
        if center.x() != 0.0 || center.y() != 0.0 {
            return Err(RenderError::InvalidRequest(
                "atom-label core element ink center must equal the local atom origin".to_owned(),
            ));
        }
        let core = attachment.core_element_ink_bounds();
        if core.min_x() < bounds.min_x()
            || core.min_y() < bounds.min_y()
            || core.max_x() > bounds.max_x()
            || core.max_y() > bounds.max_y()
        {
            return Err(RenderError::InvalidRequest(
                "atom-label core element ink must lie within the full visible ink bounds"
                    .to_owned(),
            ));
        }
        let core_index = usize::try_from(core_element_run_index).map_err(|_| {
            RenderError::InvalidRequest("atom-label core run index is not addressable".to_owned())
        })?;
        let core_run = runs.get(core_index).ok_or_else(|| {
            RenderError::InvalidRequest(
                "atom-label core run index is outside laid-out label runs".to_owned(),
            )
        })?;
        if core_run.script() != TextScript::Baseline {
            return Err(RenderError::InvalidRequest(
                "atom-label core run must use baseline script".to_owned(),
            ));
        }
        if run_roles[core_index] != AtomLabelRunRole::CoreElement
            || run_roles
                .iter()
                .filter(|role| **role == AtomLabelRunRole::CoreElement)
                .count()
                != 1
        {
            return Err(RenderError::InvalidRequest(
                "atom label requires exactly one role-identified structural run".to_owned(),
            ));
        }
        Ok(Self {
            runs,
            bounds,
            attachment,
            core_outline_support,
            core_element_run_index,
            run_roles,
            non_core_run_ink_bounds,
        })
    }
    /// Return drawing runs with fully explicit local geometry.
    #[must_use]
    pub(crate) fn runs(&self) -> &[TextRun] {
        &self.runs
    }
    /// Return the clipping rectangle for those exact drawing runs.
    #[must_use]
    pub(crate) const fn bounds(&self) -> GlyphBounds {
        self.bounds
    }

    /// Return the structural attachment geometry for the exact positioned runs.
    #[must_use]
    pub(crate) const fn attachment(&self) -> AtomLabelAttachmentGeometry {
        self.attachment
    }

    /// Return exact verified-Atkinson Hyperlegible Next outline support for the structural run.
    #[must_use]
    pub(crate) const fn core_outline_support(&self) -> &GlyphOutlineSupport {
        &self.core_outline_support
    }

    /// Return the source-issued structural element run in `runs`.
    ///
    /// This is not inferred by the atom lowerer or a presentation consumer.
    #[must_use]
    pub(crate) const fn core_element_run_index(&self) -> u32 {
        self.core_element_run_index
    }

    /// Return exact non-core Atkinson Hyperlegible Next run ink rectangles for directional clipping.
    #[must_use]
    pub(crate) fn non_core_run_ink_bounds(&self) -> &[GlyphBounds] {
        &self.non_core_run_ink_bounds
    }

    /// Choose the first conventional decoration layout that clears every bond corridor.
    ///
    /// The structural element stays invariant. Isotope placement remains in
    /// the upper-left semantic register, explicit hydrogen prefers the
    /// baseline, and formal charge tries the upper and lower corners before
    /// centered positions above and below.
    pub(crate) fn place_decorations_around_attachment_corridors(
        self,
        corridors: &[AtomLabelAttachmentCorridor],
        spacing: PositiveFinite,
        size: PositiveFinite,
        metrics: &VerifiedMoleculeLabelGlyphMetrics,
        hydrogen_side: Option<HydrogenLabelSide>,
    ) -> Result<Self, RenderError> {
        let core_index = self.core_element_run_index as usize;
        let core_bounds = self.attachment.core_element_ink_bounds();
        let mut run_bounds = Vec::with_capacity(self.runs.len());
        let mut non_core_bounds = self.non_core_run_ink_bounds.iter().copied();
        for index in 0..self.runs.len() {
            run_bounds.push(if index == core_index {
                core_bounds
            } else {
                non_core_bounds
                    .next()
                    .expect("laid-out non-core bounds match run identity")
            });
        }
        let hydrogen_index = self
            .run_roles
            .iter()
            .position(|role| *role == AtomLabelRunRole::ExplicitHydrogen);
        let hydrogen_end = hydrogen_index.map(|index| {
            if self.run_roles.get(index + 1) == Some(&AtomLabelRunRole::HydrogenCount) {
                index + 1
            } else {
                index
            }
        });
        let hydrogen_candidates = hydrogen_translations(
            hydrogen_index.zip(hydrogen_end),
            &run_bounds,
            core_bounds,
            spacing,
            corridors,
            hydrogen_side,
        )?;
        let isotope_index = self
            .run_roles
            .iter()
            .position(|role| *role == AtomLabelRunRole::Isotope);
        let isotope_candidates = isotope_translations(
            isotope_index,
            &run_bounds,
            core_bounds,
            hydrogen_index.map(|index| run_bounds[index]),
            spacing,
            corridors,
        )?;
        let charge_index = self
            .run_roles
            .iter()
            .position(|role| *role == AtomLabelRunRole::FormalCharge);
        let name_bounds = match self
            .run_roles
            .iter()
            .position(|role| *role == AtomLabelRunRole::EntityRemainder)
        {
            Some(index) => union_bounds(core_bounds, run_bounds[index])?,
            None => core_bounds,
        };
        let hydrogen_group = hydrogen_index
            .zip(hydrogen_end)
            .map(|(start, end)| union_bounds(run_bounds[start], run_bounds[end]))
            .transpose()?;
        for isotope_translation in isotope_candidates {
            for hydrogen_translation in &hydrogen_candidates {
                let hydrogen_bounds = hydrogen_group
                    .map(|bounds| translated_bounds(bounds, *hydrogen_translation))
                    .transpose()?;
                let charge_candidates = charge_translations(
                    charge_index.map(|index| run_bounds[index]),
                    name_bounds,
                    hydrogen_bounds,
                    size,
                    spacing,
                    corridors,
                )?;
                for charge_translation in charge_candidates {
                    let mut translations = vec![RunTranslation::default(); self.runs.len()];
                    if let Some(index) = isotope_index {
                        translations[index] = isotope_translation;
                    }
                    if let Some((start, end)) = hydrogen_index.zip(hydrogen_end) {
                        translations[start..=end].fill(*hydrogen_translation);
                    }
                    if let Some(index) = charge_index {
                        translations[index] = charge_translation;
                    }
                    if decoration_candidate_is_clear(
                        &run_bounds,
                        &self.run_roles,
                        &translations,
                        corridors,
                        &self.core_outline_support,
                    )? {
                        return self.rebuild_with_translations(&translations, size, metrics);
                    }
                }
            }
        }
        Err(RenderError::InvalidRequest(
            "atom-label decorations have no collision-free admitted bond corridor".to_owned(),
        ))
    }

    fn rebuild_with_translations(
        self,
        translations: &[RunTranslation],
        size: PositiveFinite,
        metrics: &VerifiedMoleculeLabelGlyphMetrics,
    ) -> Result<Self, RenderError> {
        let core_index = self.core_element_run_index as usize;
        let core_bounds = self.attachment.core_element_ink_bounds();
        let runs = self
            .runs
            .iter()
            .zip(translations)
            .map(|(run, translation)| translated_run(run, *translation))
            .collect::<Result<Vec<_>, _>>()?;
        let text_origin = RenderPoint::new(0.0, 0.0)?;
        let mut bounds = None;
        let mut updated_non_core = Vec::with_capacity(self.non_core_run_ink_bounds.len());
        for (index, run) in runs.iter().enumerate() {
            let run_bounds = metrics.run_ink_bounds_at(text_origin, size, run)?;
            bounds = Some(match bounds {
                Some(existing) => union_bounds(existing, run_bounds)?,
                None => run_bounds,
            });
            if index != core_index {
                updated_non_core.push(run_bounds);
            }
        }
        let bounds = union_bounds(
            bounds.expect("laid-out label has at least its structural run"),
            core_bounds,
        )?;
        Self::new(
            runs,
            bounds,
            self.attachment,
            self.core_outline_support,
            self.core_element_run_index,
            self.run_roles,
            updated_non_core,
        )
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
struct RunTranslation {
    x: f64,
    y: f64,
}

fn isotope_translations(
    index: Option<usize>,
    run_bounds: &[GlyphBounds],
    core_bounds: GlyphBounds,
    hydrogen: Option<GlyphBounds>,
    spacing: PositiveFinite,
    corridors: &[AtomLabelAttachmentCorridor],
) -> Result<Vec<RunTranslation>, RenderError> {
    let Some(index) = index else {
        return Ok(vec![RunTranslation::default()]);
    };
    let isotope = run_bounds[index];
    let left = core_bounds.min_x() - spacing.get() - isotope.max_x();
    // A left-facing H can be taller than its element. Keep the isotope
    // above both caps when the ordinary superscript would touch either.
    let top = hydrogen.map_or(core_bounds.min_y(), |h| core_bounds.min_y().min(h.min_y()));
    let above = top - spacing.get() - isotope.max_y();
    semantic_translations(
        isotope,
        &[
            (RunTranslation::default(), movement(-1.0, -1.0)?),
            (RunTranslation { x: 0.0, y: above }, movement(0.0, -1.0)?),
            (RunTranslation { x: left, y: 0.0 }, movement(-1.0, 0.0)?),
            (RunTranslation { x: left, y: above }, movement(-1.0, -1.0)?),
        ],
        corridors,
        spacing,
    )
}

fn hydrogen_translations(
    group: Option<(usize, usize)>,
    run_bounds: &[GlyphBounds],
    core_bounds: GlyphBounds,
    spacing: PositiveFinite,
    corridors: &[AtomLabelAttachmentCorridor],
    side: Option<HydrogenLabelSide>,
) -> Result<Vec<RunTranslation>, RenderError> {
    let Some((start, end)) = group else {
        return Ok(vec![RunTranslation::default()]);
    };
    let h = run_bounds[start];
    let group_bounds = union_bounds(h, run_bounds[end])?;
    // Mirror the font's natural element-to-H whitespace. Translating
    // the whole group preserves the count's baseline and reading order.
    let natural_gap = group_bounds.min_x() - core_bounds.max_x();
    // Center the H itself on the core, leaving its count in subscript.
    let center_x = -(h.min_x() + h.max_x()) / 2.0;
    let baseline = [
        (RunTranslation::default(), movement(1.0, 0.0)?),
        (
            RunTranslation {
                x: core_bounds.min_x() - natural_gap - group_bounds.max_x(),
                y: 0.0,
            },
            movement(-1.0, 0.0)?,
        ),
    ];
    let candidates = match side {
        Some(HydrogenLabelSide::Right) => &baseline[..1],
        Some(HydrogenLabelSide::Left) => &baseline[1..],
        Some(HydrogenLabelSide::Above) => &[(
            RunTranslation {
                x: center_x,
                y: core_bounds.min_y() - natural_gap - group_bounds.max_y(),
            },
            movement(0.0, -1.0)?,
        )],
        Some(HydrogenLabelSide::Below) => &[(
            RunTranslation {
                x: center_x,
                y: core_bounds.max_y() + natural_gap - group_bounds.min_y(),
            },
            movement(0.0, 1.0)?,
        )],
        None => &baseline[..],
    };
    let mut translations = semantic_translations(group_bounds, candidates, corridors, spacing)?;
    // At a grazing angle the transverse correction tends toward infinity.
    // An empty space large enough for another H breaks the label apart.
    let h_width = h.max_x() - h.min_x();
    translations.retain(|translation| {
        let right_gap = group_bounds.min_x() + translation.x - core_bounds.max_x();
        let left_gap = core_bounds.min_x() - group_bounds.max_x() - translation.x;
        let below_gap = group_bounds.min_y() + translation.y - core_bounds.max_y();
        let above_gap = core_bounds.min_y() - group_bounds.max_y() - translation.y;
        right_gap.max(left_gap).max(above_gap).max(below_gap) < h_width
    });
    Ok(translations)
}

fn charge_translations(
    charge: Option<GlyphBounds>,
    core_bounds: GlyphBounds,
    hydrogen: Option<GlyphBounds>,
    label_size: PositiveFinite,
    spacing: PositiveFinite,
    corridors: &[AtomLabelAttachmentCorridor],
) -> Result<Vec<RunTranslation>, RenderError> {
    let Some(charge) = charge else {
        return Ok(vec![RunTranslation::default()]);
    };
    let corner_gap = spacing.get() * 0.25;
    let right_edge = hydrogen
        .filter(|h| h.min_x() >= core_bounds.max_x())
        .map_or(core_bounds.max_x(), |h| h.max_x());
    let left_edge = hydrogen
        .filter(|h| h.max_x() <= core_bounds.min_x())
        .map_or(core_bounds.min_x(), |h| h.min_x());
    let right = right_edge + corner_gap - charge.min_x();
    let left = left_edge - corner_gap - charge.max_x();
    // The font supplies the upper register. Mirror its ink about the atom
    // center for the lower register.
    let lower = -charge.min_y() - charge.max_y();
    let mut candidates = semantic_translations(
        charge,
        &[
            (RunTranslation { x: right, y: 0.0 }, movement(1.0, -1.0)?),
            (RunTranslation { x: left, y: 0.0 }, movement(-1.0, -1.0)?),
            (RunTranslation { x: right, y: lower }, movement(1.0, 1.0)?),
            (RunTranslation { x: left, y: lower }, movement(-1.0, 1.0)?),
        ],
        corridors,
        spacing,
    )?;
    let label = hydrogen.map_or(Ok(core_bounds), |h| union_bounds(core_bounds, h))?;
    let center = -(charge.min_x() + charge.max_x()) / 2.0;
    let vertical_gap = label_size.get() * 0.15;
    candidates.extend(semantic_translations(
        charge,
        &[
            (
                RunTranslation {
                    x: center,
                    y: label.min_y() - vertical_gap - charge.max_y(),
                },
                movement(0.0, -1.0)?,
            ),
            (
                RunTranslation {
                    x: center,
                    y: label.max_y() + vertical_gap - charge.min_y(),
                },
                movement(0.0, 1.0)?,
            ),
        ],
        corridors,
        spacing,
    )?);
    // Grazing a bond can drive the transverse correction arbitrarily far.
    // A gap large enough for another core glyph separates the charge from its label.
    let core_height = core_bounds.max_y() - core_bounds.min_y();
    candidates.retain(|translation| {
        let right_gap = charge.min_x() + translation.x - label.max_x();
        let left_gap = label.min_x() - charge.max_x() - translation.x;
        let below_gap = charge.min_y() + translation.y - label.max_y();
        let above_gap = label.min_y() - charge.max_y() - translation.y;
        right_gap.max(left_gap).max(above_gap).max(below_gap) < core_height
    });
    Ok(candidates)
}

fn movement(x: f64, y: f64) -> Result<Vector2, RenderError> {
    Vector2::new(x, y)
        .and_then(Vector2::normalized)
        .map_err(|error| RenderError::InvalidRequest(error.to_string()))
}

fn semantic_translations(
    bounds: GlyphBounds,
    bases: &[(RunTranslation, Vector2)],
    corridors: &[AtomLabelAttachmentCorridor],
    spacing: PositiveFinite,
) -> Result<Vec<RunTranslation>, RenderError> {
    let mut candidates = Vec::with_capacity(bases.len() * 2);
    // Try every conventional position before sliding a sign away from its atom.
    candidates.extend(bases.iter().map(|(base, _)| *base));
    for (base, movement) in bases {
        let translated = translated_bounds(bounds, *base)?;
        let distance = corridors
            .iter()
            .filter_map(|corridor| {
                corridor.transverse_clearance_distance(translated, *movement, spacing)
            })
            .fold(0.0_f64, f64::max);
        if distance > 0.0 {
            candidates.push(RunTranslation {
                x: base.x + movement.x() * distance,
                y: base.y + movement.y() * distance,
            });
        }
    }
    candidates[bases.len()..]
        .sort_by(|first, second| first.x.hypot(first.y).total_cmp(&second.x.hypot(second.y)));
    candidates.dedup();
    Ok(candidates)
}

fn decoration_candidate_is_clear(
    run_bounds: &[GlyphBounds],
    roles: &[AtomLabelRunRole],
    translations: &[RunTranslation],
    corridors: &[AtomLabelAttachmentCorridor],
    core_outline_support: &GlyphOutlineSupport,
) -> Result<bool, RenderError> {
    let translated = run_bounds
        .iter()
        .zip(translations)
        .map(|(bounds, translation)| translated_bounds(*bounds, *translation))
        .collect::<Result<Vec<_>, _>>()?;
    for (index, bounds) in translated.iter().enumerate() {
        if roles[index] == AtomLabelRunRole::CoreElement {
            continue;
        }
        if corridors
            .iter()
            .any(|corridor| corridor.intersects(*bounds, core_outline_support))
        {
            return Ok(false);
        }
    }
    for first in 0..translated.len() {
        for second in first + 1..translated.len() {
            let first_group = semantic_group(roles[first]);
            let second_group = semantic_group(roles[second]);
            if first_group != second_group && bounds_overlap(translated[first], translated[second])
            {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn semantic_group(role: AtomLabelRunRole) -> u8 {
    match role {
        AtomLabelRunRole::CoreElement | AtomLabelRunRole::EntityRemainder => 0,
        AtomLabelRunRole::Isotope => 1,
        AtomLabelRunRole::ExplicitHydrogen | AtomLabelRunRole::HydrogenCount => 2,
        AtomLabelRunRole::FormalCharge => 3,
    }
}

fn bounds_overlap(first: GlyphBounds, second: GlyphBounds) -> bool {
    first.min_x() < second.max_x()
        && first.max_x() > second.min_x()
        && first.min_y() < second.max_y()
        && first.max_y() > second.min_y()
}

fn translated_run(run: &TextRun, translation: RunTranslation) -> Result<TextRun, RenderError> {
    TextRun::new(
        run.text(),
        run.script(),
        RenderPoint::new(
            run.origin().x() + translation.x,
            run.origin().y() + translation.y,
        )?,
        run.glyphs().to_vec(),
        run.scale(),
    )
}

fn translated_bounds(
    bounds: GlyphBounds,
    translation: RunTranslation,
) -> Result<GlyphBounds, RenderError> {
    GlyphBounds::new(
        bounds.min_x() + translation.x,
        bounds.min_y() + translation.y,
        bounds.max_x() + translation.x,
        bounds.max_y() + translation.y,
    )
}

fn union_bounds(first: GlyphBounds, second: GlyphBounds) -> Result<GlyphBounds, RenderError> {
    GlyphBounds::new(
        first.min_x().min(second.min_x()),
        first.min_y().min(second.min_y()),
        first.max_x().max(second.max_x()),
        first.max_y().max(second.max_y()),
    )
}

/// Shapes and measures one complete atom label without leaking toolkit types.
///
/// Implementors own any font-system state. They must return the same explicit
/// run geometry that a consumer paints and finite visible-ink bounds for those
/// exact runs; otherwise they return an actionable error.
pub(crate) trait GlyphMetrics {
    /// Lay out and measure the exact label under the exact requested font profile.
    fn layout_atom_label(
        &self,
        label: &AtomLabelFacts,
        font: &AtomLabelFontProfile,
    ) -> Result<LaidOutAtomLabel, RenderError>;

    /// Lay out one canonical positive decimal atom-number annotation.
    fn layout_atom_number(
        &self,
        number: u64,
        font: &AtomLabelFontProfile,
    ) -> Result<TextRun, RenderError>;
}

#[cfg(test)]
mod tests;
