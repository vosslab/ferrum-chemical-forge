//! Root dispatch and direct-Haworth replacement for the private draw stream.

use ttf_parser::Face;

use super::vector::lower_document_vector;
use super::{
    DrawLineCapV1, DrawMetadataV1, DrawPathV1, DrawRectV1, DrawRootKindV1, DrawSinkV1,
    DrawStreamErrorV1, DrawStyleV1, direct_command, direct_path, lower_text, scoped_translate,
};
use crate::DocumentRenderCompositeV1;
use crate::authored_direct_glycosidic_haworth::{
    AuthoredDirectGlycosidicHaworthDrawOpV1, AuthoredDirectGlycosidicHaworthRenderPlanV1,
};
use crate::draw_stream_molecule_v1::{lower_molecule_batch, lower_molecule_plan};
use crate::{
    DocumentRenderContentV1, DocumentRenderOutcomeV1, DocumentRenderPlanV1, DocumentTextLayoutV1,
    DocumentTextOpV1, FerrumFontEnvironment, MoleculeRenderPlanV4, RenderViewportV1,
};

fn root_kind(content: &DocumentRenderContentV1) -> DrawRootKindV1 {
    match content {
        DocumentRenderContentV1::Molecule(_) => DrawRootKindV1::Molecule,
        DocumentRenderContentV1::Text(_) => DrawRootKindV1::Text,
        DocumentRenderContentV1::Vector(_) => DrawRootKindV1::Vector,
    }
}

pub(crate) fn lower_document_plan_to_sink_v1<S: DrawSinkV1>(
    plan: &DocumentRenderPlanV1,
    sink: &mut S,
) -> Result<(), DrawStreamErrorV1<S::Error>> {
    let environment = FerrumFontEnvironment::load()
        .map_err(|error| DrawStreamErrorV1::Font(error.to_string()))?;
    let descriptor = environment.molecule_label();
    let face = Face::parse(descriptor.data(), 0)
        .map_err(|error| DrawStreamErrorV1::Font(error.to_string()))?;
    sink.begin_page(plan.page())
        .map_err(DrawStreamErrorV1::Sink)?;
    if let Some(underlay) = plan.underlay() {
        lower_document_vector(underlay, sink)?;
    }
    for outcome in plan.outcomes() {
        let DocumentRenderOutcomeV1::Root(root) = outcome else {
            continue;
        };
        sink.begin_root_with_kind(
            root.paint_order(),
            root.target().document_object_id(),
            root_kind(root.content()),
        )
        .map_err(DrawStreamErrorV1::Sink)?;
        match root.content() {
            DocumentRenderContentV1::Molecule(plan) => lower_molecule_plan(plan, &face, sink)?,
            DocumentRenderContentV1::Text(text) => lower_document_text(text, &face, sink)?,
            DocumentRenderContentV1::Vector(vector) => lower_document_vector(vector, sink)?,
        }
        sink.end_root().map_err(DrawStreamErrorV1::Sink)?;
    }
    sink.finish_page().map_err(DrawStreamErrorV1::Sink)
}

/// Lower a molecule-only plan through the same operations used by document roots.
pub(crate) fn lower_molecule_plan_to_sink_v1<S: DrawSinkV1>(
    plan: &MoleculeRenderPlanV4,
    page: RenderViewportV1,
    sink: &mut S,
) -> Result<(), DrawStreamErrorV1<S::Error>> {
    let environment = FerrumFontEnvironment::load()
        .map_err(|error| DrawStreamErrorV1::Font(error.to_string()))?;
    let descriptor = environment.molecule_label();
    let face = Face::parse(descriptor.data(), 0)
        .map_err(|error| DrawStreamErrorV1::Font(error.to_string()))?;
    sink.begin_page(page).map_err(DrawStreamErrorV1::Sink)?;
    lower_molecule_plan(plan, &face, sink)?;
    sink.finish_page().map_err(DrawStreamErrorV1::Sink)
}

/// Lower a checked bond-replacement composite without widening public backends.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn lower_document_render_composite_to_sink_v1<S: DrawSinkV1>(
    composite: &DocumentRenderCompositeV1,
    sink: &mut S,
) -> Result<(), DrawStreamErrorV1<S::Error>> {
    let environment = FerrumFontEnvironment::load()
        .map_err(|error| DrawStreamErrorV1::Font(error.to_string()))?;
    let descriptor = environment.molecule_label();
    let face = Face::parse(descriptor.data(), 0)
        .map_err(|error| DrawStreamErrorV1::Font(error.to_string()))?;
    let established = composite.established();
    let replacement = composite.replacement();
    sink.begin_page(established.page())
        .map_err(DrawStreamErrorV1::Sink)?;
    for outcome in established.outcomes() {
        let DocumentRenderOutcomeV1::Root(root) = outcome else {
            continue;
        };
        sink.begin_root_with_kind(
            root.paint_order(),
            root.target().document_object_id(),
            root_kind(root.content()),
        )
        .map_err(DrawStreamErrorV1::Sink)?;
        if root.target() == replacement.root_target()
            && root.paint_order() == replacement.root_paint_order()
        {
            let DocumentRenderContentV1::Molecule(plan) = root.content() else {
                return Err(DrawStreamErrorV1::InvalidComposite);
            };
            lower_replaced_molecule(
                plan,
                replacement.selected_keys(),
                replacement.direct(),
                &face,
                sink,
            )?;
        } else {
            match root.content() {
                DocumentRenderContentV1::Molecule(plan) => lower_molecule_plan(plan, &face, sink)?,
                DocumentRenderContentV1::Text(text) => lower_document_text(text, &face, sink)?,
                DocumentRenderContentV1::Vector(vector) => lower_document_vector(vector, sink)?,
            }
        }
        sink.end_root().map_err(DrawStreamErrorV1::Sink)?;
    }
    sink.finish_page().map_err(DrawStreamErrorV1::Sink)
}

#[cfg_attr(not(test), allow(dead_code))]
fn lower_replaced_molecule<S: DrawSinkV1>(
    plan: &MoleculeRenderPlanV4,
    selected: &std::collections::HashSet<(ferrum_document_projection::DocumentObjectIdV1, u32)>,
    direct: &AuthoredDirectGlycosidicHaworthRenderPlanV1,
    face: &Face<'_>,
    sink: &mut S,
) -> Result<(), DrawStreamErrorV1<S::Error>> {
    let mut batches = plan.batches().iter().peekable();
    let mut issues = plan.issues().iter().peekable();
    let mut emitted_direct = false;
    while batches.peek().is_some() || issues.peek().is_some() {
        let batch_next = batches.peek().map(|batch| batch.paint_order());
        let issue_next = issues.peek().map(|issue| issue.paint_order());
        let selected_target = match (batch_next, issue_next) {
            (Some(batch), Some(issue)) if batch < issue => {
                let Some(batch) = batches.next() else {
                    return Err(DrawStreamErrorV1::InvalidComposite);
                };
                if selected.contains(&(
                    batch.target().document_object_id().clone(),
                    batch.paint_order(),
                )) {
                    true
                } else {
                    lower_molecule_batch(batch, face, sink)?;
                    false
                }
            }
            (Some(_), Some(_)) | (None, Some(_)) => {
                let Some(issue) = issues.next() else {
                    return Err(DrawStreamErrorV1::InvalidComposite);
                };
                selected.contains(&(
                    issue.target().document_object_id().clone(),
                    issue.paint_order(),
                ))
            }
            (Some(_), None) => {
                let Some(batch) = batches.next() else {
                    return Err(DrawStreamErrorV1::InvalidComposite);
                };
                if selected.contains(&(
                    batch.target().document_object_id().clone(),
                    batch.paint_order(),
                )) {
                    true
                } else {
                    lower_molecule_batch(batch, face, sink)?;
                    false
                }
            }
            (None, None) => break,
        };
        if selected_target && !emitted_direct {
            lower_authored_direct_operations_to_sink_v1(direct, sink)?;
            emitted_direct = true;
        }
    }
    Ok(())
}

#[cfg_attr(not(test), allow(dead_code))]
fn lower_authored_direct_operations_to_sink_v1<S: DrawSinkV1>(
    plan: &AuthoredDirectGlycosidicHaworthRenderPlanV1,
    sink: &mut S,
) -> Result<(), DrawStreamErrorV1<S::Error>> {
    for operation in plan.operations() {
        sink.begin_direct_target_group(operation.authored_child_order())
            .map_err(DrawStreamErrorV1::Sink)?;
        match operation {
            AuthoredDirectGlycosidicHaworthDrawOpV1::OrdinaryLine {
                endpoints, width, ..
            } => direct_path(
                sink,
                *endpoints,
                plan.paint(),
                *width,
                DrawLineCapV1::Round,
                DrawMetadataV1::DirectGlycosidicOrdinary,
            )?,
            AuthoredDirectGlycosidicHaworthDrawOpV1::HaworthFrontStroke {
                endpoints,
                width,
                ..
            } => direct_path(
                sink,
                *endpoints,
                plan.paint(),
                *width,
                DrawLineCapV1::Round,
                DrawMetadataV1::DirectGlycosidicQ1,
            )?,
            AuthoredDirectGlycosidicHaworthDrawOpV1::RoundedFrontWedge { commands, .. } => {
                let mut lowered = Vec::new();
                lowered
                    .try_reserve(commands.len())
                    .map_err(|_| DrawStreamErrorV1::ResourceExhausted)?;
                for command in commands {
                    lowered.push(direct_command(*command));
                }
                sink.draw_path(
                    &DrawPathV1 { commands: lowered },
                    DrawStyleV1 {
                        fill: Some(plan.paint()),
                        stroke: None,
                        fill_rule: None,
                    },
                    DrawMetadataV1::DirectGlycosidicW1,
                )
                .map_err(DrawStreamErrorV1::Sink)?;
            }
        }
        sink.end_direct_target_group()
            .map_err(DrawStreamErrorV1::Sink)?;
    }
    Ok(())
}

fn lower_document_text<S: DrawSinkV1>(
    text: &DocumentTextOpV1,
    face: &Face<'_>,
    sink: &mut S,
) -> Result<(), DrawStreamErrorV1<S::Error>> {
    sink.begin_document_text()
        .map_err(DrawStreamErrorV1::Sink)?;
    scoped_translate(text.anchor(), sink, |sink| {
        if let Some(background) = text.background() {
            let bounds = text.bounds();
            let width = super::vector::positive_difference(bounds.max_x(), bounds.min_x())?;
            let height = super::vector::positive_difference(bounds.max_y(), bounds.min_y())?;
            sink.fill_rect(
                DrawRectV1 {
                    origin: super::vector::point(bounds.min_x(), bounds.min_y())?,
                    width,
                    height,
                },
                background,
                DrawMetadataV1::DocumentTextBackground,
            )
            .map_err(DrawStreamErrorV1::Sink)?;
        }
        match text.operation() {
            DocumentTextLayoutV1::Fixed(operation) => lower_text(operation, face, sink),
            DocumentTextLayoutV1::Presentation(operation) => {
                super::text::lower_presentation_text(operation, face, sink)
            }
        }
    })?;
    sink.end_document_text().map_err(DrawStreamErrorV1::Sink)
}
