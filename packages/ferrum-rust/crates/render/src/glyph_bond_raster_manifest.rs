//! Measurement-manifest publication for glyph-bond raster diagnostics.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use sha2::{Digest, Sha256};

use super::{
    GlyphBondRasterBondIdentity, GlyphBondRasterError, GlyphBondRasterFixtureIdentity,
    GlyphBondRasterLayer, GlyphBondRasterLayers, GlyphBondRasterRelation,
    RUST_FINAL_INK_CAPTURE_PROFILE_ID,
};

fn write_hashed_layer(
    directory: &Path,
    name: &str,
    layer: &GlyphBondRasterLayer,
) -> Result<MeasurementLayerV2, GlyphBondRasterError> {
    let path = directory.join(name);
    layer.write_png(&path)?;
    let bytes = fs::read(&path).map_err(|source| GlyphBondRasterError::Write { path, source })?;
    Ok(MeasurementLayerV2 {
        relative_path: name.to_owned(),
        sha256: sha256_hex(&bytes),
    })
}

fn write_layers(
    directory: &Path,
    prefix: &str,
    layers: &BTreeMap<String, GlyphBondRasterLayer>,
) -> Result<BTreeMap<String, MeasurementLayerV2>, GlyphBondRasterError> {
    let mut names = BTreeMap::new();
    for (index, (identity, layer)) in layers.iter().enumerate() {
        let name = format!("{prefix}_{index:04}.png");
        names.insert(
            identity.clone(),
            write_hashed_layer(directory, &name, layer)?,
        );
    }
    Ok(names)
}

fn validate_bond_identities(
    core_masks: &BTreeMap<String, GlyphBondRasterLayer>,
    footprints: &BTreeMap<String, GlyphBondRasterLayer>,
    bonds: &[GlyphBondRasterBondIdentity],
) -> Result<(), GlyphBondRasterError> {
    let mut identities = BTreeSet::new();
    for bond in bonds {
        if !identities.insert(&bond.bond_id) {
            return Err(GlyphBondRasterError::DuplicateBondIdentity {
                bond_id: bond.bond_id.clone(),
            });
        }
        if !footprints.contains_key(&bond.bond_id) {
            return Err(GlyphBondRasterError::MissingBondFootprint {
                bond_id: bond.bond_id.clone(),
            });
        }
        for atom_id in [&bond.start_atom, &bond.end_atom] {
            if !core_masks.contains_key(atom_id) {
                return Err(GlyphBondRasterError::MissingCoreGlyph {
                    bond_id: bond.bond_id.clone(),
                    atom_id: atom_id.clone(),
                });
            }
        }
    }
    if let Some(identity) = footprints
        .keys()
        .find(|identity| !identities.contains(*identity))
    {
        return Err(GlyphBondRasterError::UnidentifiedBondFootprint {
            bond_id: identity.clone(),
        });
    }
    Ok(())
}

fn validate_atom_elements(
    core_masks: &BTreeMap<String, GlyphBondRasterLayer>,
    elements: &BTreeMap<String, String>,
) -> Result<(), GlyphBondRasterError> {
    for atom_id in core_masks.keys() {
        if !elements.contains_key(atom_id) {
            return Err(GlyphBondRasterError::MissingCoreElement {
                atom_id: atom_id.clone(),
            });
        }
    }
    if let Some(atom_id) = elements
        .keys()
        .find(|atom_id| !core_masks.contains_key(*atom_id))
    {
        return Err(GlyphBondRasterError::StaleCoreElement {
            atom_id: atom_id.clone(),
        });
    }
    Ok(())
}

pub(super) fn write_measurement_manifest_v2(
    layers: &GlyphBondRasterLayers,
    directory: &Path,
    fixture: &GlyphBondRasterFixtureIdentity,
    bonds: &[GlyphBondRasterBondIdentity],
) -> Result<PathBuf, GlyphBondRasterError> {
    fs::create_dir_all(directory).map_err(|source| GlyphBondRasterError::CreateDirectory {
        path: directory.to_owned(),
        source,
    })?;
    validate_bond_identities(
        &layers.target_core_glyph_masks,
        &layers.final_bond_footprints,
        bonds,
    )?;
    validate_atom_elements(
        &layers.target_core_glyph_masks,
        &layers.target_core_glyph_elements,
    )?;
    if layers.full_label_masks.len() != layers.target_core_glyph_masks.len()
        || layers
            .target_core_glyph_masks
            .keys()
            .any(|atom_id| !layers.full_label_masks.contains_key(atom_id))
    {
        return Err(GlyphBondRasterError::IncompleteFullLabelMasks);
    }
    if layers.normal_composite.width() != 3200 || layers.normal_composite.height() != 3200 {
        return Err(GlyphBondRasterError::UnexpectedCaptureProfileExtent {
            width: layers.normal_composite.width(),
            height: layers.normal_composite.height(),
        });
    }

    let composite_name = "final_composite.png".to_owned();
    let composite = write_hashed_layer(directory, &composite_name, &layers.normal_composite)?;
    let core_names = write_layers(directory, "core_glyph", &layers.target_core_glyph_masks)?;
    let full_label_names = write_layers(directory, "full_label", &layers.full_label_masks)?;
    let footprint_names = write_layers(directory, "final_bond", &layers.final_bond_footprints)?;
    let atoms = core_names
        .into_iter()
        .map(|(atom_id, core_glyph_layer)| MeasurementAtomV2 {
            atom_id: atom_id.clone(),
            core_glyph_layer,
            full_label_layer: full_label_names
                .get(&atom_id)
                .expect("validated full-label layer")
                .clone(),
        })
        .collect();
    let bond_layers = bonds
        .iter()
        .map(|bond| MeasurementBondV2 {
            bond_id: bond.bond_id.clone(),
            final_bond_layer: footprint_names
                .get(&bond.bond_id)
                .expect("validated bond footprint")
                .clone(),
        })
        .collect();
    let graph = MeasurementGraphV2 {
        atoms: layers
            .target_core_glyph_elements
            .iter()
            .map(|(atom_id, element)| MeasurementGraphAtomV2 {
                atom_id: atom_id.clone(),
                element: element.clone(),
            })
            .collect(),
        bonds: bonds
            .iter()
            .map(|identity| MeasurementGraphBondV2 {
                bond_id: identity.bond_id.clone(),
                start_atom_id: identity.start_atom.clone(),
                end_atom_id: identity.end_atom.clone(),
                style: identity.style.clone(),
            })
            .collect(),
    };
    let manifest = MeasurementManifestV2 {
        schema: "ferrum-measure-stack-raster-layers-v2",
        fixture_id: fixture.fixture_id.clone(),
        fixture_cdml_sha256: fixture.fixture_cdml_sha256.clone(),
        capture_profile: MeasurementCaptureProfileV2::rust_final_ink(),
        graph,
        composite_layer: composite,
        atom_layers: atoms,
        bond_layers,
        expected_relations: fixture.expected_relations.clone(),
        negative_cases: fixture.negative_cases.clone(),
    };
    let path = directory.join("raster_layer_manifest_v2.json");
    let document = serde_json::to_vec_pretty(&manifest)
        .map_err(|error| GlyphBondRasterError::Manifest(error.to_string()))?;
    fs::write(&path, document).map_err(|source| GlyphBondRasterError::Write {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct MeasurementManifestV2 {
    schema: &'static str,
    fixture_id: String,
    fixture_cdml_sha256: String,
    capture_profile: MeasurementCaptureProfileV2,
    graph: MeasurementGraphV2,
    composite_layer: MeasurementLayerV2,
    atom_layers: Vec<MeasurementAtomV2>,
    bond_layers: Vec<MeasurementBondV2>,
    expected_relations: Vec<GlyphBondRasterRelation>,
    negative_cases: Vec<GlyphBondRasterRelation>,
}

#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct MeasurementCaptureProfileV2 {
    profile_id: &'static str,
    source_rect: [f64; 4],
    pixel_width: u32,
    pixel_height: u32,
    device_pixel_ratio: f64,
    scene_evaluation: &'static str,
}

impl MeasurementCaptureProfileV2 {
    const fn rust_final_ink() -> Self {
        Self {
            profile_id: RUST_FINAL_INK_CAPTURE_PROFILE_ID,
            source_rect: [-200.0, -200.0, 400.0, 400.0],
            pixel_width: 3200,
            pixel_height: 3200,
            device_pixel_ratio: 8.0,
            scene_evaluation: "raw_final_ink",
        }
    }
}

#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct MeasurementGraphV2 {
    atoms: Vec<MeasurementGraphAtomV2>,
    bonds: Vec<MeasurementGraphBondV2>,
}

#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct MeasurementGraphAtomV2 {
    atom_id: String,
    element: String,
}

#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct MeasurementGraphBondV2 {
    bond_id: String,
    start_atom_id: String,
    end_atom_id: String,
    style: String,
}

#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct MeasurementAtomV2 {
    atom_id: String,
    core_glyph_layer: MeasurementLayerV2,
    full_label_layer: MeasurementLayerV2,
}

#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct MeasurementBondV2 {
    bond_id: String,
    final_bond_layer: MeasurementLayerV2,
}

#[derive(Clone, Serialize)]
#[serde(deny_unknown_fields)]
struct MeasurementLayerV2 {
    relative_path: String,
    sha256: String,
}

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
