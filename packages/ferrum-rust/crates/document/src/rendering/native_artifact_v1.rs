//! Private whole-document native-artifact preparation for Ferrum.
//!
//! This owner prepares immutable bytes from one authenticated observation.  Qt
//! chooses and fences destinations; `artifact_publication_v1` owns the actual
//! descriptor-relative replacement protocol.

use std::{num::NonZeroU32, path::PathBuf};

use crate::{
    DocumentRenderObservationErrorV1, SessionDocumentObservationV1,
    artifact_publication_v1::{
        ArtifactPublicationErrorV1, ArtifactPublicationOutcomeV1, ArtifactPublicationRequestV1,
        RetainedSourceFileGuardV1, publish_artifact_v1,
    },
    derive_document_render_observation_with_profile_v2,
};
use ferrum_render::{
    DepictionProfileV1, DocumentRenderOutcomeV1, DocumentRenderPlanCompositionError,
    DocumentVectorOpV1, DocumentVectorRootV1, LOCAL_PDF_COMPLETED_BYTES_V1,
    LOCAL_PDF_DRAW_PATH_COMMANDS_V1, LOCAL_PDF_PLAN_ITEMS_V1, LOCAL_PNG_ENCODED_BYTES_V1,
    LOCAL_PNG_RAW_RGBA_BYTES_V1, LOCAL_SVG_COMPLETED_BYTES_V1, PathCommandV1, PdfRenderError,
    PngBackgroundV1, PngPixelSizeV1, PngRenderError, PositiveFinite, RenderBatchContentV4,
    RenderPaintV3, RenderPoint, Rgb24, StrokeV1, SvgOutputBudgetV1, SvgRenderError,
    compose_document_render_plan_v1, local_pdf_render_request_v1, local_png_render_request_v1,
    render_document_plan_to_pdf_v1, render_document_plan_to_png_v1,
    render_document_plan_to_svg_with_budget_v1,
};
use thiserror::Error;

/// Closed artifact profiles available to the ordinary native Qt export route.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DocumentNativeArtifactProfileV1 {
    /// Complete whole-page SVG within the ordinary local SVG policy.
    Svg,
    /// Complete whole-page vector PDF within the ordinary local PDF policy.
    Pdf,
    /// Transparent PNG with one output pixel per Rust page point.
    PngOnePixelPerPointTransparent,
}

/// The document member class selected by one static artifact highlight.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DocumentNativeHighlightTargetV1 {
    /// Select one retained atom by literal CDML ID.
    Atom,
    /// Select one retained bond by literal CDML ID.
    Bond,
}

/// One checked, non-mutating static highlight request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentNativeHighlightV1 {
    target_id: String,
    target: DocumentNativeHighlightTargetV1,
    color: Rgb24,
}

impl DocumentNativeHighlightV1 {
    /// Construct one literal-CDML-ID highlight.
    #[must_use]
    pub fn new(target_id: String, target: DocumentNativeHighlightTargetV1, color: Rgb24) -> Self {
        Self {
            target_id,
            target,
            color,
        }
    }
}

impl DocumentNativeArtifactProfileV1 {
    /// Return the stable format label used by the private adapter.
    #[must_use]
    pub const fn format_name(self) -> &'static str {
        match self {
            Self::Svg => "svg",
            Self::Pdf => "pdf",
            Self::PngOnePixelPerPointTransparent => "png",
        }
    }
}

/// Immutable completed bytes bound to one observed document revision and digest.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreparedDocumentNativeArtifactV1 {
    profile: DocumentNativeArtifactProfileV1,
    source_revision: u64,
    source_digest: [u8; 32],
    bytes: Vec<u8>,
}

impl PreparedDocumentNativeArtifactV1 {
    /// Return the closed artifact profile.
    #[must_use]
    pub const fn profile(&self) -> DocumentNativeArtifactProfileV1 {
        self.profile
    }

    /// Return the authenticated source revision.
    #[must_use]
    pub const fn source_revision(&self) -> u64 {
        self.source_revision
    }

    /// Return the authenticated source digest.
    #[must_use]
    pub const fn source_digest(&self) -> &[u8; 32] {
        &self.source_digest
    }

    /// Return the completed immutable artifact bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

/// Prepare one complete native artifact from an exact immutable observation.
///
/// The observation is copied from its UI-affine session before this call.  The
/// request fence is checked before rendering, and no mutable session is touched.
///
/// # Errors
///
/// Returns a typed provenance, complete-plan, page-geometry, or sink-policy
/// failure before any destination publication begins.
pub fn prepare_document_native_artifact_v1(
    observation: &SessionDocumentObservationV1,
    expected_revision: u64,
    expected_digest: [u8; 32],
    profile: DocumentNativeArtifactProfileV1,
) -> Result<PreparedDocumentNativeArtifactV1, DocumentNativeArtifactErrorV1> {
    prepare_document_native_artifact_with_profile_v1(
        observation,
        expected_revision,
        expected_digest,
        profile,
        DepictionProfileV1::ferrum_default(),
    )
}

/// Prepare one native artifact with an explicit immutable depiction profile.
pub fn prepare_document_native_artifact_with_profile_v1(
    observation: &SessionDocumentObservationV1,
    expected_revision: u64,
    expected_digest: [u8; 32],
    profile: DocumentNativeArtifactProfileV1,
    depiction_profile: DepictionProfileV1,
) -> Result<PreparedDocumentNativeArtifactV1, DocumentNativeArtifactErrorV1> {
    prepare_document_native_artifact_with_presentation_v1(
        observation,
        expected_revision,
        expected_digest,
        profile,
        depiction_profile,
        &[],
    )
}

/// Prepare one native artifact with an explicit depiction profile and static underlay.
pub fn prepare_document_native_artifact_with_presentation_v1(
    observation: &SessionDocumentObservationV1,
    expected_revision: u64,
    expected_digest: [u8; 32],
    profile: DocumentNativeArtifactProfileV1,
    depiction_profile: DepictionProfileV1,
    highlights: &[DocumentNativeHighlightV1],
) -> Result<PreparedDocumentNativeArtifactV1, DocumentNativeArtifactErrorV1> {
    let snapshot = observation.snapshot();
    if snapshot.revision() != expected_revision || snapshot.digest() != &expected_digest {
        return Err(DocumentNativeArtifactErrorV1::ProvenanceMismatch);
    }
    let render_observation =
        derive_document_render_observation_with_profile_v2(observation, depiction_profile)?;
    let mut plan = compose_document_render_plan_v1(render_observation.resolved())?;
    if !highlights.is_empty() {
        plan = plan.with_underlay(static_highlight_underlay(
            render_observation.resolved(),
            highlights,
        )?);
    }
    if plan
        .outcomes()
        .iter()
        .any(|outcome| matches!(outcome, DocumentRenderOutcomeV1::Exclusion(_)))
    {
        return Err(DocumentNativeArtifactErrorV1::ExcludedRoots);
    }

    let bytes = match profile {
        DocumentNativeArtifactProfileV1::Svg => {
            let budget = SvgOutputBudgetV1::new(LOCAL_SVG_COMPLETED_BYTES_V1)
                .map_err(DocumentNativeArtifactErrorV1::Svg)?;
            render_document_plan_to_svg_with_budget_v1(&plan, budget)
                .map_err(DocumentNativeArtifactErrorV1::Svg)?
                .into_artifact()
                .into_string()
                .into_bytes()
        }
        DocumentNativeArtifactProfileV1::Pdf => {
            let request = local_pdf_render_request_v1(
                LOCAL_PDF_COMPLETED_BYTES_V1,
                LOCAL_PDF_PLAN_ITEMS_V1,
                LOCAL_PDF_DRAW_PATH_COMMANDS_V1,
            )
            .map_err(DocumentNativeArtifactErrorV1::Pdf)?;
            render_document_plan_to_pdf_v1(&plan, request)
                .map_err(DocumentNativeArtifactErrorV1::Pdf)?
                .into_artifact()
                .into_bytes()
        }
        DocumentNativeArtifactProfileV1::PngOnePixelPerPointTransparent => {
            let pixels = page_pixels(plan.page().width(), plan.page().height())?;
            let request = local_png_render_request_v1(
                pixels,
                PngBackgroundV1::Transparent,
                LOCAL_PNG_RAW_RGBA_BYTES_V1,
                LOCAL_PNG_ENCODED_BYTES_V1,
            );
            render_document_plan_to_png_v1(&plan, request)
                .map_err(DocumentNativeArtifactErrorV1::Png)?
                .into_artifact()
                .into_bytes()
        }
    };

    Ok(PreparedDocumentNativeArtifactV1 {
        profile,
        source_revision: snapshot.revision(),
        source_digest: *snapshot.digest(),
        bytes,
    })
}

/// Publish a prepared receipt through the authoritative descriptor-relative owner.
///
/// An optional retained source guard rejects direct and observed hard-link aliases
/// of a locally admitted source.  Callers consume the receipt because a failed
/// publication may have reached the destination and must not be replayed blindly.
///
/// # Errors
///
/// Returns the publisher's typed not-started, invalid-destination, or
/// possibly-published outcome.
pub fn publish_prepared_document_native_artifact_v1(
    receipt: PreparedDocumentNativeArtifactV1,
    destination: PathBuf,
    retained_source: Option<RetainedSourceFileGuardV1>,
) -> Result<ArtifactPublicationOutcomeV1, ArtifactPublicationErrorV1> {
    let request = ArtifactPublicationRequestV1::new(destination, receipt.into_bytes());
    let request = match retained_source {
        Some(source) => request.with_retained_source(source),
        None => request,
    };
    publish_artifact_v1(request)
}

fn page_pixels(width: f64, height: f64) -> Result<PngPixelSizeV1, DocumentNativeArtifactErrorV1> {
    let width = page_dimension_to_pixels(width, "width")?;
    let height = page_dimension_to_pixels(height, "height")?;
    Ok(PngPixelSizeV1::new(width, height))
}

fn page_dimension_to_pixels(
    dimension: f64,
    axis: &'static str,
) -> Result<NonZeroU32, DocumentNativeArtifactErrorV1> {
    let rounded = dimension.ceil();
    if !rounded.is_finite() || rounded <= 0.0 || rounded > f64::from(u32::MAX) {
        return Err(DocumentNativeArtifactErrorV1::PageDimension { axis, dimension });
    }
    let pixels = rounded as u32;
    NonZeroU32::new(pixels).ok_or(DocumentNativeArtifactErrorV1::PageDimension { axis, dimension })
}

/// Failure while preparing an ordinary native document artifact.
#[derive(Debug, Error)]
pub enum DocumentNativeArtifactErrorV1 {
    /// A static highlight did not identify exactly one paintable document member.
    #[error("static highlight {0:?} did not resolve to one paintable target")]
    HighlightTarget(String),
    /// The caller's revision/digest fence does not name this observation.
    #[error("native artifact source provenance did not match the requested revision and digest")]
    ProvenanceMismatch,
    /// The immutable observation could not produce Ferrum's closed render observation.
    #[error(transparent)]
    Observation(#[from] DocumentRenderObservationErrorV1),
    /// The immutable observation could not compose into one whole-page plan.
    #[error(transparent)]
    Composition(#[from] DocumentRenderPlanCompositionError),
    /// A normal complete artifact would omit one or more document roots.
    #[error("the render plan excluded one or more document roots")]
    ExcludedRoots,
    /// The page cannot be represented as one-pixel-per-point PNG dimensions.
    #[error("native PNG page {axis} {dimension} cannot become a positive u32 pixel dimension")]
    PageDimension { axis: &'static str, dimension: f64 },
    /// The SVG sink rejected the complete document or local profile.
    #[error(transparent)]
    Svg(#[from] SvgRenderError),
    /// The PDF sink rejected the complete document or local profile.
    #[error(transparent)]
    Pdf(#[from] PdfRenderError),
    /// The PNG sink rejected the complete document or local profile.
    #[error(transparent)]
    Png(#[from] PngRenderError),
}

fn static_highlight_underlay(
    observation: &ferrum_render::ResolvedDocumentRenderV2,
    highlights: &[DocumentNativeHighlightV1],
) -> Result<DocumentVectorRootV1, DocumentNativeArtifactErrorV1> {
    let mut operations = Vec::new();
    for highlight in highlights {
        let targets = match highlight.target {
            DocumentNativeHighlightTargetV1::Atom => observation
                .projection()
                .molecules()
                .iter()
                .flat_map(|molecule| molecule.atoms())
                .filter(|value| value.source_id() == Some(highlight.target_id.as_str()))
                .map(|value| value.document_object_id())
                .collect::<Vec<_>>(),
            DocumentNativeHighlightTargetV1::Bond => observation
                .projection()
                .molecules()
                .iter()
                .flat_map(|molecule| molecule.bonds())
                .filter(|value| value.source_id() == Some(highlight.target_id.as_str()))
                .map(|value| value.document_object_id())
                .collect::<Vec<_>>(),
        };
        let [target] = targets.as_slice() else {
            return Err(DocumentNativeArtifactErrorV1::HighlightTarget(
                highlight.target_id.clone(),
            ));
        };
        let batch = observation
            .molecule_plans()
            .iter()
            .flat_map(|entry| entry.plan().batches())
            .find(|value| value.target().document_object_id() == *target);
        match (highlight.target, batch.map(|value| value.content())) {
            (DocumentNativeHighlightTargetV1::Bond, Some(RenderBatchContentV4::Bond(bond))) => {
                let axis = bond.attachment_axis();
                operations.push(
                    DocumentVectorOpV1::path(
                        vec![
                            PathCommandV1::MoveTo(axis.start()),
                            PathCommandV1::LineTo(axis.end()),
                        ],
                        Some(StrokeV1::new(
                            RenderPaintV3::authored_rgb24(highlight.color.clone()),
                            PositiveFinite::new(14.0).expect("positive fixed halo width"),
                        )),
                        None,
                    )
                    .map_err(|_| {
                        DocumentNativeArtifactErrorV1::HighlightTarget(highlight.target_id.clone())
                    })?,
                );
            }
            (DocumentNativeHighlightTargetV1::Atom, Some(RenderBatchContentV4::Atom(atom))) => {
                let bounds = atom.label().full_ink_bounds();
                let center = bounds.center().map_err(|_| {
                    DocumentNativeArtifactErrorV1::HighlightTarget(highlight.target_id.clone())
                })?;
                operations.push(
                    DocumentVectorOpV1::ellipse(
                        RenderPoint::new(
                            atom.atom_local_anchor().x() + center.x(),
                            atom.atom_local_anchor().y() + center.y(),
                        )
                        .map_err(|_| {
                            DocumentNativeArtifactErrorV1::HighlightTarget(
                                highlight.target_id.clone(),
                            )
                        })?,
                        PositiveFinite::new((bounds.max_x() - bounds.min_x()) * 0.6 + 9.0)
                            .map_err(|_| {
                                DocumentNativeArtifactErrorV1::HighlightTarget(
                                    highlight.target_id.clone(),
                                )
                            })?,
                        PositiveFinite::new((bounds.max_y() - bounds.min_y()) * 0.6 + 9.0)
                            .map_err(|_| {
                                DocumentNativeArtifactErrorV1::HighlightTarget(
                                    highlight.target_id.clone(),
                                )
                            })?,
                        None,
                        Some(RenderPaintV3::authored_rgb24(highlight.color.clone())),
                    )
                    .map_err(|_| {
                        DocumentNativeArtifactErrorV1::HighlightTarget(highlight.target_id.clone())
                    })?,
                );
            }
            (DocumentNativeHighlightTargetV1::Atom, None) => {
                let Some(center) = hidden_atom_center(observation, target) else {
                    return Err(DocumentNativeArtifactErrorV1::HighlightTarget(
                        highlight.target_id.clone(),
                    ));
                };
                operations.push(
                    DocumentVectorOpV1::ellipse(
                        center,
                        PositiveFinite::new(9.0).expect("positive fixed halo radius"),
                        PositiveFinite::new(9.0).expect("positive fixed halo radius"),
                        None,
                        Some(RenderPaintV3::authored_rgb24(highlight.color.clone())),
                    )
                    .map_err(|_| {
                        DocumentNativeArtifactErrorV1::HighlightTarget(highlight.target_id.clone())
                    })?,
                );
            }
            _ => {
                return Err(DocumentNativeArtifactErrorV1::HighlightTarget(
                    highlight.target_id.clone(),
                ));
            }
        }
    }
    DocumentVectorRootV1::new(operations).map_err(|_| {
        DocumentNativeArtifactErrorV1::HighlightTarget("invalid static highlight".to_owned())
    })
}

fn hidden_atom_center(
    observation: &ferrum_render::ResolvedDocumentRenderV2,
    atom_id: &ferrum_document_projection::DocumentObjectIdV1,
) -> Option<RenderPoint> {
    for molecule in observation.projection().molecules() {
        for bond in molecule.bonds() {
            let Some(endpoint) = (if bond.start().object_id() == Some(atom_id) {
                Some(true)
            } else if bond.end().object_id() == Some(atom_id) {
                Some(false)
            } else {
                None
            }) else {
                continue;
            };
            let Some(batch) = observation
                .molecule_plans()
                .iter()
                .flat_map(|entry| entry.plan().batches())
                .find(|value| value.target().document_object_id() == bond.document_object_id())
            else {
                continue;
            };
            let RenderBatchContentV4::Bond(rendered) = batch.content() else {
                continue;
            };
            let axis = rendered.attachment_axis();
            return Some(if endpoint { axis.start() } else { axis.end() });
        }
    }
    None
}
