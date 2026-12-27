//! Render temporary Mg--N coordination for chlorophyll a and b.
//!
//! Run from `packages/ferrum-rust` with a sealed native adapter path and an
//! output directory:
//!
//! ```text
//! cargo run --release --locked -p ferrum-api --example coordination_chlorophyll -- \
//!   /path/to/libferrum_chem.dylib output
//! ```

use std::{error::Error, fs, io, path::Path};

use ferrum_api::{CoordinationAtomIndexV1, CoordinationSpecV1, render_coordination_graph_svg_v1};
use ferrum_chemistry::NativeChemEngine;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Chlorophyll a, retained verbatim from `LECT13/chemistry/light.yaml`.
const CHLOROPHYLL_A: &str = "CCC1=C(C2=NC1=CC3=C(C4=C([N-]3)C(=C5[C@H]([C@@H](C(=N5)C=C6C(=C(C(=C2)[N-]6)C=C)C)C)CCC(=O)OC/C=C(\\C)/CCC[C@H](C)CCC[C@H](C)CCCC(C)C)[C@H](C4=O)C(=O)OC)C)C.[Mg+2]";
/// Chlorophyll b, retained verbatim from `LECT13/chemistry/light.yaml`.
const CHLOROPHYLL_B: &str = "CCC1=C(C2=NC1=CC3=C(C4=C([N-]3)C(=C5[C@H]([C@@H](C(=N5)C=C6C(=C(C(=C2)[N-]6)C=C)C)C)CCC(=O)OC/C=C(\\C)/CCC[C@H](C)CCC[C@H](C)CCCC(C)C)[C@H](C4=O)C(=O)OC)C)C=O.[Mg+2]";

struct ChlorophyllExample {
    name: &'static str,
    smiles: &'static str,
    magnesium: usize,
}

const EXAMPLES: &[ChlorophyllExample] = &[
    ChlorophyllExample {
        name: "chlorophyll_a",
        smiles: CHLOROPHYLL_A,
        magnesium: 64,
    },
    ChlorophyllExample {
        name: "chlorophyll_b",
        smiles: CHLOROPHYLL_B,
        magnesium: 65,
    },
];

const NITROGEN_DONORS: [usize; 4] = [5, 12, 18, 25];

fn main() -> Result<()> {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let [adapter, output] = arguments.as_slice() else {
        return Err(
            io::Error::other("usage: coordination_chlorophyll ADAPTER OUTPUT_DIRECTORY").into(),
        );
    };
    let engine = NativeChemEngine::load(Path::new(adapter))?;
    let output = Path::new(output);
    fs::create_dir_all(output)?;
    for example in EXAMPLES {
        let graph = engine.smiles_to_molecule(example.smiles)?;
        let specification = CoordinationSpecV1::new(
            CoordinationAtomIndexV1(example.magnesium),
            NITROGEN_DONORS
                .into_iter()
                .map(CoordinationAtomIndexV1)
                .collect(),
        );
        let svg = render_coordination_graph_svg_v1(&engine, graph.molecule(), &specification)?;
        require_coordination_links(
            &svg,
            example.name,
            graph.molecule().atoms().len() + graph.molecule().bonds().len(),
            example.magnesium,
            &NITROGEN_DONORS,
        )?;
        require_atoms_inside_viewport(&svg, example.name)?;
        fs::write(output.join(format!("{}.svg", example.name)), svg)?;
    }
    Ok(())
}

fn require_atoms_inside_viewport(svg: &str, name: &str) -> Result<()> {
    const INK_SAFE_MARGIN: f64 = 20.0;
    let view_box = svg
        .split("viewBox=\"")
        .nth(1)
        .and_then(|value| value.split('"').next())
        .ok_or_else(|| io::Error::other(format!("{name} has no SVG viewport")))?;
    let dimensions = view_box
        .split_whitespace()
        .skip(2)
        .map(str::parse::<f64>)
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|_| io::Error::other(format!("{name} has an invalid SVG viewport")))?;
    let [width, height] = dimensions.as_slice() else {
        return Err(io::Error::other(format!("{name} has an incomplete SVG viewport")).into());
    };
    let atoms = svg
        .split("data-ferrum-space=\"atom-local\" transform=\"translate(")
        .skip(1)
        .map(|entry| entry.split(')').next().unwrap_or_default())
        .map(|point| {
            point
                .split_whitespace()
                .map(str::parse::<f64>)
                .collect::<std::result::Result<Vec<_>, _>>()
        })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|_| io::Error::other(format!("{name} has an invalid atom position")))?;
    if atoms.is_empty()
        || atoms.iter().any(|point| match point.as_slice() {
            [x, y] => {
                *x < INK_SAFE_MARGIN
                    || *x > *width - INK_SAFE_MARGIN
                    || *y < INK_SAFE_MARGIN
                    || *y > *height - INK_SAFE_MARGIN
            }
            _ => true,
        })
    {
        return Err(
            io::Error::other(format!("{name} has an atom outside its safe viewport")).into(),
        );
    }
    Ok(())
}

fn require_coordination_links(
    svg: &str,
    name: &str,
    first_coordination_source_order: usize,
    magnesium: usize,
    donors: &[usize],
) -> Result<()> {
    // Ferrum emits clipped dash segments as individual SVG lines rather than a
    // browser-dependent dasharray. The native renderer therefore has no
    // `stroke-dasharray` attribute in a valid coordination artifact.
    if svg.contains("stroke-dasharray") {
        return Err(io::Error::other(format!("{name} used non-native dash styling")).into());
    }
    if !svg.contains("viewBox=") {
        return Err(io::Error::other(format!("{name} has no page-sized SVG viewport")).into());
    }
    let magnesium_center = atom_center(svg, magnesium, name)?;
    for (offset, donor) in donors.iter().enumerate() {
        let donor_center = atom_center(svg, *donor, name)?;
        let group = source_group(svg, first_coordination_source_order + offset, name)?;
        require_dashed_metal_donor_ink(group, magnesium_center, donor_center, name)?;
    }
    if source_group(svg, first_coordination_source_order + donors.len(), name).is_ok() {
        return Err(io::Error::other(format!(
            "{name} published source groups after its declared coordination links"
        ))
        .into());
    }
    Ok(())
}

fn atom_center(svg: &str, source_order: usize, name: &str) -> Result<[f64; 2]> {
    let group = source_group(svg, source_order, name)?;
    if !group.starts_with(" data-ferrum-space=\"atom-local\"") {
        return Err(io::Error::other(format!(
            "{name} source order {source_order} is not an atom-local group"
        ))
        .into());
    }
    let transform = attribute_after(group, "transform=\"translate(", name)?;
    parse_point(transform.split(')').next().unwrap_or_default(), name)
}

fn source_group<'a>(svg: &'a str, source_order: usize, name: &str) -> Result<&'a str> {
    let marker = format!("<g data-ferrum-source-order=\"{source_order}\"");
    let (_, remainder) = svg
        .split_once(&marker)
        .ok_or_else(|| io::Error::other(format!("{name} omits source order {source_order}")))?;
    Ok(remainder
        .split("<g data-ferrum-source-order=\"")
        .next()
        .expect("split always yields one segment"))
}

fn require_dashed_metal_donor_ink(
    group: &str,
    magnesium: [f64; 2],
    donor: [f64; 2],
    name: &str,
) -> Result<()> {
    if !group.starts_with(" data-ferrum-space=\"scene\"") {
        return Err(
            io::Error::other(format!("{name} coordination link is not scene-local")).into(),
        );
    }
    let axis = [donor[0] - magnesium[0], donor[1] - magnesium[1]];
    let squared_length = axis[0] * axis[0] + axis[1] * axis[1];
    if squared_length <= f64::EPSILON {
        return Err(io::Error::other(format!("{name} has coincident Mg and donor centers")).into());
    }
    let mut segments = 0_usize;
    for line in group.split("<line ").skip(1) {
        let line = line.split("/>").next().unwrap_or_default();
        let first = line_point(line, "x1", "y1", name)?;
        let second = line_point(line, "x2", "y2", name)?;
        require_link_point(first, magnesium, axis, squared_length, name)?;
        require_link_point(second, magnesium, axis, squared_length, name)?;
        segments += 1;
    }
    if segments < 2 {
        return Err(io::Error::other(format!(
            "{name} coordination link is not rendered as clipped dash segments"
        ))
        .into());
    }
    Ok(())
}

fn line_point(line: &str, x_name: &str, y_name: &str, name: &str) -> Result<[f64; 2]> {
    Ok([
        attribute_after(line, &format!("{x_name}=\""), name)?.parse()?,
        attribute_after(line, &format!("{y_name}=\""), name)?.parse()?,
    ])
}

fn require_link_point(
    point: [f64; 2],
    magnesium: [f64; 2],
    axis: [f64; 2],
    squared_length: f64,
    name: &str,
) -> Result<()> {
    let offset = [point[0] - magnesium[0], point[1] - magnesium[1]];
    let cross = (offset[0] * axis[1] - offset[1] * axis[0]).abs();
    let progress = (offset[0] * axis[0] + offset[1] * axis[1]) / squared_length;
    if cross > squared_length.sqrt() * 0.01 || !(0.0..=1.0).contains(&progress) {
        return Err(
            io::Error::other(format!("{name} coordination segment leaves its Mg--N axis")).into(),
        );
    }
    Ok(())
}

fn attribute_after<'a>(text: &'a str, marker: &str, name: &str) -> Result<&'a str> {
    text.split_once(marker)
        .map(|(_, value)| value.split('"').next().unwrap_or_default())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| io::Error::other(format!("{name} has malformed SVG geometry")).into())
}

fn parse_point(text: &str, name: &str) -> Result<[f64; 2]> {
    let values = text
        .split_whitespace()
        .map(str::parse::<f64>)
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|_| io::Error::other(format!("{name} has invalid SVG coordinates")))?;
    let [x, y] = values.as_slice() else {
        return Err(io::Error::other(format!("{name} has incomplete SVG coordinates")).into());
    };
    Ok([*x, *y])
}
