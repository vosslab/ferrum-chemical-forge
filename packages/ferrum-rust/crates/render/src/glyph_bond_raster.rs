//! Test-only 8x raster layers for independent glyph-bond alignment measurement.
//!
//! The diagnostic consumes accepted V4 batches through the ordinary private
//! draw stream. It does not expose a product, PyO3, CLI, or Qt API.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use thiserror::Error;
use ttf_parser::Face;

use crate::draw_stream_molecule_v1::lower_molecule_batch;
use crate::draw_stream_v1::{
    DrawSinkV1, DrawStreamErrorV1, lower_atom_label_core_run_to_sink_v1,
    lower_molecule_plan_to_sink_v1, scoped_translate,
};
use crate::{
    FerrumFontEnvironment, MoleculeRenderPlanV4, RenderBatchContentV4, RenderTarget,
    RenderViewportV1,
};

#[path = "glyph_bond_raster_manifest.rs"]
mod glyph_bond_raster_manifest;
#[path = "glyph_bond_raster_sink.rs"]
mod glyph_bond_raster_sink;

use glyph_bond_raster_sink::RasterSink;

pub(crate) const GLYPH_BOND_RASTER_SCALE: u32 = 8;

pub const RUST_FINAL_INK_CAPTURE_PROFILE_ID: &str = "rust_final_ink_8x_400_square_v1";

pub(super) const MAX_RASTER_PIXELS: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct GlyphBondRasterBondIdentity {
    pub(super) bond_id: String,
    pub(super) start_atom: String,
    pub(super) end_atom: String,
    pub(super) style: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GlyphBondRasterFixtureIdentity {
    pub(super) fixture_id: String,
    pub(super) fixture_cdml_sha256: String,
    pub(super) expected_relations: Vec<GlyphBondRasterRelation>,
    pub(super) negative_cases: Vec<GlyphBondRasterRelation>,
}

impl GlyphBondRasterFixtureIdentity {
    pub fn from_cdml(
        fixture_id: impl Into<String>,
        fixture_cdml: &str,
        expected_relations: Vec<GlyphBondRasterRelation>,
        negative_cases: Vec<GlyphBondRasterRelation>,
    ) -> Self {
        Self {
            fixture_id: fixture_id.into(),
            fixture_cdml_sha256: glyph_bond_raster_manifest::sha256_hex(fixture_cdml.as_bytes()),
            expected_relations,
            negative_cases,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct GlyphBondRasterRelation {
    relation: String,
    subject_id: String,
    object_id: String,
    expectation: String,
}

impl GlyphBondRasterRelation {
    pub fn new(
        relation: impl Into<String>,
        subject_id: impl Into<String>,
        object_id: impl Into<String>,
        expectation: impl Into<String>,
    ) -> Self {
        Self {
            relation: relation.into(),
            subject_id: subject_id.into(),
            object_id: object_id.into(),
            expectation: expectation.into(),
        }
    }
}

impl GlyphBondRasterBondIdentity {
    /// Construct one closed fixture graph bond identity.
    pub fn new(
        bond_id: impl Into<String>,
        start_atom: impl Into<String>,
        end_atom: impl Into<String>,
        style: impl Into<String>,
    ) -> Self {
        Self {
            bond_id: bond_id.into(),
            start_atom: start_atom.into(),
            end_atom: end_atom.into(),
            style: style.into(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GlyphBondRasterSourceMapping {
    atom_target_sources: BTreeMap<String, String>,
    atom_source_elements: BTreeMap<String, String>,
    bond_target_sources: BTreeMap<String, String>,
}

impl GlyphBondRasterSourceMapping {
    pub fn new(
        atom_target_sources: BTreeMap<String, String>,
        bond_target_sources: BTreeMap<String, String>,
    ) -> Self {
        let atom_source_elements = atom_target_sources
            .values()
            .map(|source_id| (source_id.clone(), "unknown".to_owned()))
            .collect();
        Self {
            atom_target_sources,
            atom_source_elements,
            bond_target_sources,
        }
    }

    #[must_use]
    pub fn with_atom_elements(
        atom_target_sources: BTreeMap<String, String>,
        atom_source_elements: BTreeMap<String, String>,
        bond_target_sources: BTreeMap<String, String>,
    ) -> Self {
        Self {
            atom_target_sources,
            atom_source_elements,
            bond_target_sources,
        }
    }
}

#[derive(Debug)]
pub struct GlyphBondRasterLayer {
    pixmap: tiny_skia::Pixmap,
}

impl GlyphBondRasterLayer {
    pub fn width(&self) -> u32 {
        self.pixmap.width()
    }

    pub fn height(&self) -> u32 {
        self.pixmap.height()
    }

    #[must_use]
    pub fn nontransparent_pixels(&self) -> usize {
        self.pixmap
            .pixels()
            .iter()
            .filter(|pixel| pixel.alpha() != 0)
            .count()
    }

    pub(super) fn write_png(&self, path: &Path) -> Result<(), GlyphBondRasterError> {
        let bytes = glyph_bond_raster_sink::encode_png(&self.pixmap)?;
        fs::write(path, bytes).map_err(|source| GlyphBondRasterError::Write {
            path: path.to_owned(),
            source,
        })
    }
}

#[derive(Debug)]
pub struct GlyphBondRasterLayers {
    pub(super) normal_composite: GlyphBondRasterLayer,
    pub(super) target_core_glyph_masks: BTreeMap<String, GlyphBondRasterLayer>,
    pub(super) full_label_masks: BTreeMap<String, GlyphBondRasterLayer>,
    pub(super) target_core_glyph_elements: BTreeMap<String, String>,
    pub(super) final_bond_footprints: BTreeMap<String, GlyphBondRasterLayer>,
}

impl GlyphBondRasterLayers {
    #[must_use]
    pub fn normal_composite(&self) -> &GlyphBondRasterLayer {
        &self.normal_composite
    }

    #[must_use]
    pub fn target_core_glyph_masks(&self) -> &BTreeMap<String, GlyphBondRasterLayer> {
        &self.target_core_glyph_masks
    }

    #[must_use]
    pub fn full_label_masks(&self) -> &BTreeMap<String, GlyphBondRasterLayer> {
        &self.full_label_masks
    }

    #[must_use]
    pub fn final_bond_footprints(&self) -> &BTreeMap<String, GlyphBondRasterLayer> {
        &self.final_bond_footprints
    }

    pub fn write_measurement_manifest_v2(
        &self,
        directory: &Path,
        fixture: &GlyphBondRasterFixtureIdentity,
        bonds: &[GlyphBondRasterBondIdentity],
    ) -> Result<PathBuf, GlyphBondRasterError> {
        glyph_bond_raster_manifest::write_measurement_manifest_v2(self, directory, fixture, bonds)
    }
}

#[derive(Debug, Error)]
pub enum GlyphBondRasterError {
    #[error("8x glyph-bond raster dimensions are not representable")]
    RasterDimensionsUnsupported,
    #[error("8x glyph-bond raster needs {required} pixels, over the {limit} pixel limit")]
    RasterAllocationLimit { required: u64, limit: u64 },
    #[error("could not allocate 8x glyph-bond raster")]
    RasterAllocationFailed,
    #[error("glyph-bond raster contains non-finite geometry")]
    NonFiniteGeometry,
    #[error("could not parse verified Atkinson Hyperlegible Next outline face: {0}")]
    Font(String),
    #[error("required Atkinson Hyperlegible Next glyph {glyph_index} has no usable outline")]
    MissingGlyphOutline { glyph_index: u32 },
    #[error("could not encode diagnostic PNG: {0}")]
    Png(String),
    #[error("could not create diagnostic directory {path}: {source}")]
    CreateDirectory {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("could not write diagnostic artifact {path}: {source}")]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("could not serialize diagnostic manifest: {0}")]
    Manifest(String),
    #[error("fixture bond identity {bond_id} is repeated")]
    DuplicateBondIdentity { bond_id: String },
    #[error("fixture bond identity {bond_id} has no rendered footprint")]
    MissingBondFootprint { bond_id: String },
    #[error("fixture bond identity {bond_id} references absent core glyph {atom_id}")]
    MissingCoreGlyph { bond_id: String, atom_id: String },
    #[error("target core glyph {atom_id} has no fixture element identity")]
    MissingCoreElement { atom_id: String },
    #[error("fixture element identity {atom_id} has no target core glyph")]
    StaleCoreElement { atom_id: String },
    #[error("each target core glyph needs one matching full-label mask")]
    IncompleteFullLabelMasks,
    #[error("V2 Rust final-ink capture must use the fixed 3200x3200 profile, got {width}x{height}")]
    UnexpectedCaptureProfileExtent { width: u32, height: u32 },
    #[error("rendered bond footprint {bond_id} has no fixture graph identity")]
    UnidentifiedBondFootprint { bond_id: String },
    #[error("rendered {kind} target {target_id} has no fixture source identity")]
    MissingSourceMapping {
        kind: &'static str,
        target_id: String,
    },
    #[error("fixture {kind} source identity {source_id} is repeated")]
    DuplicateSourceMapping {
        kind: &'static str,
        source_id: String,
    },
    #[error("fixture source mapping contains stale {kind} target {target_id}")]
    StaleSourceMapping {
        kind: &'static str,
        target_id: String,
    },
}

pub fn rasterize_glyph_bond_layers(
    plan: &MoleculeRenderPlanV4,
    viewport: RenderViewportV1,
    source_mapping: &GlyphBondRasterSourceMapping,
) -> Result<GlyphBondRasterLayers, GlyphBondRasterError> {
    let mut normal = RasterSink::new(viewport)?;
    lower_molecule_plan_to_sink_v1(plan, viewport, &mut normal).map_err(map_draw_error)?;

    let environment = FerrumFontEnvironment::load()
        .map_err(|error| GlyphBondRasterError::Font(error.to_string()))?;
    let face = Face::parse(environment.molecule_label().data(), 0)
        .map_err(|error| GlyphBondRasterError::Font(error.to_string()))?;
    let mut target_core_glyph_masks = BTreeMap::new();
    let mut full_label_masks = BTreeMap::new();
    let mut final_bond_footprints = BTreeMap::new();
    for batch in plan.batches() {
        let target_id = target_identity(batch.target());
        match batch.content() {
            RenderBatchContentV4::Atom(atom) => {
                let mut core = RasterSink::new(viewport)?;
                core.begin_page(viewport)?;
                core.begin_molecule_target_group(
                    batch.target(),
                    batch.paint_order(),
                    batch.coordinate_space(),
                )?;
                scoped_translate(atom.atom_local_anchor(), &mut core, |sink| {
                    lower_atom_label_core_run_to_sink_v1(atom.label(), &face, sink)
                })
                .map_err(map_draw_error)?;
                core.end_molecule_batch()?;
                core.finish_page()?;
                let source_id = source_mapping
                    .atom_target_sources
                    .get(&target_id)
                    .ok_or_else(|| GlyphBondRasterError::MissingSourceMapping {
                        kind: "atom",
                        target_id: target_id.clone(),
                    })?;
                target_core_glyph_masks.insert(source_id.clone(), core.into_layer());
                let mut full_label = RasterSink::new(viewport)?;
                full_label.begin_page(viewport)?;
                lower_molecule_batch(batch, &face, &mut full_label).map_err(map_draw_error)?;
                full_label.finish_page()?;
                full_label_masks.insert(source_id.clone(), full_label.into_layer());
            }
            RenderBatchContentV4::Bond(_) => {
                let mut footprint = RasterSink::new(viewport)?;
                footprint.begin_page(viewport)?;
                lower_molecule_batch(batch, &face, &mut footprint).map_err(map_draw_error)?;
                footprint.finish_page()?;
                let source_id = source_mapping
                    .bond_target_sources
                    .get(&target_id)
                    .ok_or_else(|| GlyphBondRasterError::MissingSourceMapping {
                        kind: "bond",
                        target_id: target_id.clone(),
                    })?;
                final_bond_footprints.insert(source_id.clone(), footprint.into_layer());
            }
            RenderBatchContentV4::CompactGroup(_) => {}
        }
    }
    validate_source_mapping(
        &source_mapping.atom_target_sources,
        &target_core_glyph_masks,
        plan,
        "atom",
    )?;
    validate_source_mapping(
        &source_mapping.bond_target_sources,
        &final_bond_footprints,
        plan,
        "bond",
    )?;
    Ok(GlyphBondRasterLayers {
        normal_composite: normal.into_layer(),
        target_core_glyph_masks,
        full_label_masks,
        target_core_glyph_elements: source_mapping.atom_source_elements.clone(),
        final_bond_footprints,
    })
}

fn target_identity(target: &RenderTarget) -> String {
    target.document_object_id().as_str().to_owned()
}

fn validate_source_mapping(
    mapping: &BTreeMap<String, String>,
    layers: &BTreeMap<String, GlyphBondRasterLayer>,
    plan: &MoleculeRenderPlanV4,
    kind: &'static str,
) -> Result<(), GlyphBondRasterError> {
    let expected_targets = plan
        .batches()
        .iter()
        .filter(|batch| {
            matches!(
                (kind, batch.content()),
                ("atom", RenderBatchContentV4::Atom(_)) | ("bond", RenderBatchContentV4::Bond(_))
            )
        })
        .map(|batch| target_identity(batch.target()))
        .collect::<BTreeSet<_>>();
    for target_id in &expected_targets {
        if !mapping.contains_key(target_id) {
            return Err(GlyphBondRasterError::MissingSourceMapping {
                kind,
                target_id: target_id.clone(),
            });
        }
    }
    if let Some(target_id) = mapping
        .keys()
        .find(|target_id| !expected_targets.contains(*target_id))
    {
        return Err(GlyphBondRasterError::StaleSourceMapping {
            kind,
            target_id: target_id.clone(),
        });
    }
    let mut source_ids = BTreeSet::new();
    for source_id in mapping.values() {
        if !source_ids.insert(source_id) {
            return Err(GlyphBondRasterError::DuplicateSourceMapping {
                kind,
                source_id: source_id.clone(),
            });
        }
    }
    if layers.len() != source_ids.len() {
        return Err(GlyphBondRasterError::RasterAllocationFailed);
    }
    Ok(())
}

fn map_draw_error(error: DrawStreamErrorV1<GlyphBondRasterError>) -> GlyphBondRasterError {
    match error {
        DrawStreamErrorV1::ResourceExhausted => GlyphBondRasterError::RasterAllocationFailed,
        DrawStreamErrorV1::NonFiniteGeometry => GlyphBondRasterError::NonFiniteGeometry,
        DrawStreamErrorV1::Font(message) => GlyphBondRasterError::Font(message),
        DrawStreamErrorV1::MissingGlyphOutline { glyph_index } => {
            GlyphBondRasterError::MissingGlyphOutline { glyph_index }
        }
        DrawStreamErrorV1::InvalidComposite => GlyphBondRasterError::NonFiniteGeometry,
        DrawStreamErrorV1::Sink(error) => error,
    }
}

#[cfg(test)]
#[path = "glyph_bond_raster_tests.rs"]
mod tests;
