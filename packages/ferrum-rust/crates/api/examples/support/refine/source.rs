//! Source-preserving updates to an authored reaction's initial CDML drawing.

use std::collections::BTreeMap;
use std::error::Error;

use ferrum_geometry::parse_length_pt;
use xot::{NameId, Node, SpanInfoKey, Xot};

const CDML_NAMESPACE: &str = "urn:ferrum:cdml";

/// Replace selected atom coordinates, keyed by `molecule_id/atom_id`.
///
/// # Errors
///
/// Returns an error if the CDML is malformed, a target is missing or ambiguous,
/// or a replacement coordinate is nonfinite.
pub fn update_cdml(
    text: &str,
    positions: &BTreeMap<String, [f64; 2]>,
) -> Result<String, Box<dyn Error>> {
    let mut tree = Xot::new();
    let (document, spans) = tree.parse_with_span_info(text)?;
    let root = tree.document_element(document)?;
    if !is_cdml_element(&tree, root, "cdml") {
        return Err("expected a Ferrum CDML document".into());
    }

    let id = tree.add_name("id");
    let axes = [tree.add_name("x"), tree.add_name("y")];
    let mut replacements = Vec::new();
    for (key, coordinates) in positions {
        let (molecule_id, atom_id) = key
            .split_once('/')
            .ok_or_else(|| format!("expected a molecule/atom key, got {key}"))?;
        let molecule = unique_child(&tree, root, "molecule", Some((id, molecule_id)), key)?;
        let atom = unique_child(&tree, molecule, "atom", Some((id, atom_id)), key)?;
        let point = unique_child(&tree, atom, "point", None, key)?;

        for ((axis, axis_name), coordinate) in axes.into_iter().zip(["x", "y"]).zip(coordinates) {
            if !coordinate.is_finite() {
                return Err(format!("CDML coordinate {axis_name} for {key} must be finite").into());
            }
            let original = tree
                .get_attribute(point, axis)
                .ok_or_else(|| format!("missing CDML coordinate {axis_name} for {key}"))?;
            if parse_length_pt(original) == Some(*coordinate) {
                continue;
            }
            let span = spans
                .get(SpanInfoKey::AttributeValue(point, axis))
                .ok_or_else(|| {
                    format!("missing source span for CDML coordinate {axis_name} of {key}")
                })?;
            replacements.push((*span, coordinate.to_string()));
        }
    }

    let mut output = text.to_owned();
    replacements.sort_unstable_by_key(|(span, _)| span.start);
    for (span, replacement) in replacements.into_iter().rev() {
        output.replace_range(span.range(), &replacement);
    }
    Ok(output)
}

fn unique_child(
    tree: &Xot,
    parent: Node,
    local: &str,
    id: Option<(NameId, &str)>,
    key: &str,
) -> Result<Node, Box<dyn Error>> {
    let mut matches = tree.children(parent).filter(|&node| {
        is_cdml_element(tree, node, local)
            && id.is_none_or(|(name, value)| tree.get_attribute(node, name) == Some(value))
    });
    let target = matches
        .next()
        .ok_or_else(|| format!("missing CDML {local} for {key}"))?;
    if matches.next().is_some() {
        return Err(format!("ambiguous CDML {local} for {key}").into());
    }
    Ok(target)
}

fn is_cdml_element(tree: &Xot, node: Node, local: &str) -> bool {
    tree.element(node)
        .is_some_and(|element| tree.name_ns_str(element.name()) == (local, CDML_NAMESPACE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_only_changed_coordinates_of_the_qualified_atom() -> Result<(), Box<dyn Error>> {
        let original = "<?xml version='1.0'?>\n\
            <c:cdml xmlns:c='urn:ferrum:cdml' xmlns:foreign='urn:extension'>\n\
            <!-- preserved -->\n\
            <c:molecule id='first'><c:atom id='o'><c:point x='8' y='7'/></c:atom></c:molecule>\n\
            <c:molecule id='second'><c:atom id='&#111;'>\n\
            <foreign:point x='8' y='7'/><c:point y = '1in' x = '8'/>\n\
            </c:atom></c:molecule>\n\
            </c:cdml>\n";
        let positions = BTreeMap::from([("second/o".into(), [10.5, 72.0])]);
        let updated = update_cdml(original, &positions)?;
        assert_eq!(updated, original.replace("x = '8'", "x = '10.5'"));
        Ok(())
    }

    #[test]
    fn rejects_an_ambiguous_target() {
        let original = r#"<cdml xmlns="urn:ferrum:cdml"><molecule id="m">
            <atom id="o"><point x="1" y="2"/></atom><atom id="o"/>
            </molecule></cdml>"#;
        let positions = BTreeMap::from([("m/o".into(), [10.5, 72.0])]);
        assert!(update_cdml(original, &positions).is_err());
    }
}
