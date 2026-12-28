//! PDF export preflight for traversal, outlines, and exclusion report bytes.

use ttf_parser::{Face, GlyphId, OutlineBuilder};

use crate::draw_stream_v1;
use crate::verified_molecule_label_glyph_metrics::is_verified_outlineless_whitespace_glyph;
use crate::{
    DocumentRenderContentV1, DocumentRenderOutcomeV1, DocumentRenderPlanV1, DocumentTextLayoutV1,
    DocumentVectorOpV1, FerrumFontEnvironment, PresentationTextOp, RenderOp, TextOp,
};

use super::{
    PdfComplexityResourceV1, PdfPlanComplexityBudgetV1, PdfRenderComplexityObservationV1,
    PdfRenderError,
};

/// Measure all PDF-side structural work without retaining a draw stream or report.
///
/// This direct borrowed traversal deliberately precedes report cloning, sink
/// construction, and `pdf-writer` allocation. It bounds only work after the
/// caller has already constructed a validated render plan.
pub(super) fn measure_document_plan_complexity_v1(
    plan: &DocumentRenderPlanV1,
    budget: PdfPlanComplexityBudgetV1,
) -> Result<PdfRenderComplexityObservationV1, PdfRenderError> {
    let environment =
        FerrumFontEnvironment::load().map_err(|error| PdfRenderError::Font(error.to_string()))?;
    let descriptor = environment.molecule_label();
    let face = Face::parse(descriptor.data(), 0)
        .map_err(|error| PdfRenderError::Font(error.to_string()))?;
    let mut counter = PdfComplexityCounterV1::new(budget);

    if let Some(underlay) = plan.underlay() {
        for operation in underlay.operations() {
            counter.add(PdfComplexityResourceV1::PlanItems, 1)?;
            match operation {
                DocumentVectorOpV1::Path { commands, .. } => {
                    counter.add(PdfComplexityResourceV1::DrawPathCommands, commands.len())?
                }
                DocumentVectorOpV1::Ellipse { .. } => {
                    counter.add(PdfComplexityResourceV1::DrawPathCommands, 6)?
                }
            }
        }
    }

    for outcome in plan.outcomes() {
        counter.add(PdfComplexityResourceV1::PlanItems, 1)?;
        match outcome {
            DocumentRenderOutcomeV1::Exclusion(exclusion) => {
                counter.add(
                    PdfComplexityResourceV1::ExclusionReportBytes,
                    exclusion.target().document_object_id().as_str().len(),
                )?;
                counter.add(
                    PdfComplexityResourceV1::ExclusionReportBytes,
                    exclusion.feature().len(),
                )?;
            }
            DocumentRenderOutcomeV1::Root(root) => match root.content() {
                DocumentRenderContentV1::Molecule(molecule) => {
                    for batch in molecule.batches() {
                        counter.add(PdfComplexityResourceV1::PlanItems, 1)?;
                        for operation in batch.operations() {
                            counter.add(PdfComplexityResourceV1::PlanItems, 1)?;
                            measure_molecule_operation(&operation, &face, &mut counter)?;
                        }
                    }
                }
                DocumentRenderContentV1::Text(text) => {
                    measure_document_text(text.operation(), &face, &mut counter)?;
                }
                DocumentRenderContentV1::Vector(vector) => {
                    for operation in vector.operations() {
                        counter.add(PdfComplexityResourceV1::PlanItems, 1)?;
                        match operation {
                            DocumentVectorOpV1::Path { commands, .. } => counter
                                .add(PdfComplexityResourceV1::DrawPathCommands, commands.len())?,
                            DocumentVectorOpV1::Ellipse { .. } => {
                                counter.add(PdfComplexityResourceV1::DrawPathCommands, 6)?
                            }
                        }
                    }
                }
            },
        }
    }
    Ok(counter.observation())
}

fn measure_molecule_operation(
    operation: &RenderOp,
    face: &Face<'_>,
    counter: &mut PdfComplexityCounterV1,
) -> Result<(), PdfRenderError> {
    match operation {
        RenderOp::Line(_) => counter.add(PdfComplexityResourceV1::DrawPathCommands, 2),
        RenderOp::DoubleBondCarrierMark(_) => {
            counter.add(PdfComplexityResourceV1::DrawPathCommands, 2)
        }
        RenderOp::Path(path) => counter.add(
            PdfComplexityResourceV1::DrawPathCommands,
            path.commands().len(),
        ),
        RenderOp::Mask(_) => Ok(()),
        RenderOp::Ellipse(_) => counter.add(PdfComplexityResourceV1::DrawPathCommands, 6),
        RenderOp::Text(text) => measure_text_operation(text, face, counter),
    }
}

fn measure_document_text(
    text: &DocumentTextLayoutV1,
    face: &Face<'_>,
    counter: &mut PdfComplexityCounterV1,
) -> Result<(), PdfRenderError> {
    match text {
        DocumentTextLayoutV1::Fixed(text) => measure_text_operation(text, face, counter),
        DocumentTextLayoutV1::Presentation(text) => {
            measure_presentation_text_operation(text, face, counter)
        }
    }
}

fn measure_text_operation(
    operation: &TextOp,
    regular_face: &Face<'_>,
    counter: &mut PdfComplexityCounterV1,
) -> Result<(), PdfRenderError> {
    let bold = draw_stream_v1::entity_label_outline_face(operation.face())
        .map_err(|error| PdfRenderError::Font(error.to_string()))?;
    let face = bold.as_ref().unwrap_or(regular_face);
    for run in operation.runs() {
        counter.add(PdfComplexityResourceV1::PlanItems, 1)?;
        for glyph in run.glyphs() {
            counter.add(PdfComplexityResourceV1::PlanItems, 1)?;
            let glyph_id = u16::try_from(glyph.glyph_index()).map_err(|_| {
                PdfRenderError::MissingGlyphOutline {
                    glyph_index: glyph.glyph_index(),
                }
            })?;
            let mut builder = CountingOutlineBuilderV1 {
                counter,
                segments: false,
                error: None,
            };
            let outlined = face.outline_glyph(GlyphId(glyph_id), &mut builder);
            if let Some(error) = builder.error {
                return Err(error);
            }
            if outlined.is_none() || !builder.segments {
                return Err(PdfRenderError::MissingGlyphOutline {
                    glyph_index: glyph.glyph_index(),
                });
            }
        }
    }
    Ok(())
}

fn measure_presentation_text_operation(
    operation: &PresentationTextOp,
    regular_face: &Face<'_>,
    counter: &mut PdfComplexityCounterV1,
) -> Result<(), PdfRenderError> {
    let bold = draw_stream_v1::entity_label_outline_face(operation.face())
        .map_err(|error| PdfRenderError::Font(error.to_string()))?;
    let face = bold.as_ref().unwrap_or(regular_face);
    for run in operation.runs() {
        counter.add(PdfComplexityResourceV1::PlanItems, 1)?;
        for (scalar, glyph) in run.text().chars().zip(run.glyphs()) {
            counter.add(PdfComplexityResourceV1::PlanItems, 1)?;
            let glyph_id = u16::try_from(glyph.glyph_index()).map_err(|_| {
                PdfRenderError::MissingGlyphOutline {
                    glyph_index: glyph.glyph_index(),
                }
            })?;
            let mut builder = CountingOutlineBuilderV1 {
                counter,
                segments: false,
                error: None,
            };
            let outlined = face.outline_glyph(GlyphId(glyph_id), &mut builder);
            if let Some(error) = builder.error {
                return Err(error);
            }
            if outlined.is_none() || !builder.segments {
                if is_verified_outlineless_whitespace_glyph(face, scalar, glyph.glyph_index()) {
                    continue;
                }
                return Err(PdfRenderError::MissingGlyphOutline {
                    glyph_index: glyph.glyph_index(),
                });
            }
        }
    }
    Ok(())
}

struct PdfComplexityCounterV1 {
    budget: PdfPlanComplexityBudgetV1,
    plan_items: usize,
    draw_path_commands: usize,
    exclusion_report_bytes: usize,
}

impl PdfComplexityCounterV1 {
    const fn new(budget: PdfPlanComplexityBudgetV1) -> Self {
        Self {
            budget,
            plan_items: 0,
            draw_path_commands: 0,
            exclusion_report_bytes: 0,
        }
    }

    fn add(
        &mut self,
        resource: PdfComplexityResourceV1,
        amount: usize,
    ) -> Result<(), PdfRenderError> {
        let (observed, limit) = match resource {
            PdfComplexityResourceV1::PlanItems => {
                (&mut self.plan_items, self.budget.max_plan_items)
            }
            PdfComplexityResourceV1::DrawPathCommands => (
                &mut self.draw_path_commands,
                self.budget.max_draw_path_commands,
            ),
            PdfComplexityResourceV1::ExclusionReportBytes => (
                &mut self.exclusion_report_bytes,
                self.budget.max_exclusion_report_bytes,
            ),
        };
        *observed = observed
            .checked_add(amount)
            .ok_or(PdfRenderError::ComplexityCountOverflow { resource })?;
        if *observed > limit {
            return Err(PdfRenderError::ComplexityLimitExceeded {
                resource,
                limit,
                observed: *observed,
            });
        }
        Ok(())
    }

    const fn observation(&self) -> PdfRenderComplexityObservationV1 {
        PdfRenderComplexityObservationV1 {
            plan_items: self.plan_items,
            draw_path_commands: self.draw_path_commands,
            exclusion_report_bytes: self.exclusion_report_bytes,
        }
    }
}

struct CountingOutlineBuilderV1<'a> {
    counter: &'a mut PdfComplexityCounterV1,
    segments: bool,
    error: Option<PdfRenderError>,
}

impl CountingOutlineBuilderV1<'_> {
    fn command(&mut self, segment: bool) {
        if self.error.is_none() {
            if let Err(error) = self
                .counter
                .add(PdfComplexityResourceV1::DrawPathCommands, 1)
            {
                self.error = Some(error);
            } else if segment {
                self.segments = true;
            }
        }
    }
}

impl OutlineBuilder for CountingOutlineBuilderV1<'_> {
    fn move_to(&mut self, _: f32, _: f32) {
        self.command(false);
    }
    fn line_to(&mut self, _: f32, _: f32) {
        self.command(true);
    }
    fn quad_to(&mut self, _: f32, _: f32, _: f32, _: f32) {
        self.command(true);
    }
    fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {
        self.command(true);
    }
    fn close(&mut self) {
        self.command(false);
    }
}
