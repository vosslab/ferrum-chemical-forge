//! Project molecule children and resolve their bond endpoint references.

use std::collections::HashMap;

use ferrum_core::{BondOrder, BondStyle};
use ferrum_document_projection::{
    AtomProjectionV1, BondEndpointKindV1, BondEndpointV1, BondProjectionV1, DocumentObjectIdV1,
    MoleculeProjectionChildrenV1, MoleculeProjectionV1, NonAtomVertexKindV1,
    NonAtomVertexProjectionV1, ProjectionError, ProjectionIssueCodeV1, ProjectionIssueV1,
    RichTextV1,
};

use crate::atom_mark_projection::atom_marks;
use crate::compact_group_projection_v1::compact_group;
use crate::{TypedChild, TypedClass, TypedRecord};

use super::record_facts::{
    context, font_facts, optional_bool, optional_color, optional_haworth_position,
    optional_positive, optional_positive_integer, optional_scalar, optional_signed_spacing,
    optional_transparent_color, optional_visibility, point, projection_issue_from_record_v1,
};

pub(super) fn molecule(
    child: &TypedChild,
    version: Option<&str>,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Result<MoleculeProjectionV1, ProjectionError> {
    let record = child.record();
    let endpoints = endpoint_index(record)?;
    let mut atoms = Vec::new();
    let mut compact_groups = Vec::new();
    let mut non_atom_vertices = Vec::new();
    let mut bonds = Vec::new();
    for nested in record.typed_children() {
        match nested.record().class() {
            TypedClass::Atom => {
                let atom = atom(nested, record, issues)?;
                atoms.push(atom);
            }
            TypedClass::CompactGroup => {
                compact_groups.push(compact_group(nested)?);
                non_atom_vertices.push(non_atom_vertex(nested, NonAtomVertexKindV1::CompactGroup)?);
            }
            TypedClass::MoleculeText => {
                non_atom_vertices.push(non_atom_vertex(nested, NonAtomVertexKindV1::MoleculeText)?)
            }
            TypedClass::Query => {
                non_atom_vertices.push(non_atom_vertex(nested, NonAtomVertexKindV1::Query)?)
            }
            TypedClass::Bond => {
                bonds.push(bond(nested, version, &endpoints, issues)?);
            }
            _ => {}
        }
    }
    MoleculeProjectionV1::try_new(
        crate::projection_identity_v1::projection_document_object_id_from_record_v1(record)?,
        crate::projection_local_object_key_from_record_v1(record)?,
        record.attribute("id").map(str::to_owned),
        record.attribute("name").map(str::to_owned),
        MoleculeProjectionChildrenV1 {
            atoms,
            compact_groups,
            non_atom_vertices,
            bonds,
        },
    )
    .map_err(|source| ProjectionError::InvalidValue {
        context: context(record),
        field: "molecule children",
        value: source.to_string(),
    })
}

fn non_atom_vertex(
    child: &TypedChild,
    kind: NonAtomVertexKindV1,
) -> Result<NonAtomVertexProjectionV1, ProjectionError> {
    let record = child.record();
    Ok(NonAtomVertexProjectionV1::new(
        crate::projection_identity_v1::projection_document_object_id_from_record_v1(record)?,
        crate::projection_local_object_key_from_record_v1(record)?,
        record.attribute("id").map(str::to_owned),
        child.position(),
        kind,
    ))
}

#[derive(Clone)]
struct EndpointTarget {
    id: DocumentObjectIdV1,
    kind: BondEndpointKindV1,
}

fn endpoint_index(
    record: &TypedRecord,
) -> Result<HashMap<String, EndpointTarget>, ProjectionError> {
    let mut endpoints = HashMap::new();
    for child in record.typed_children() {
        let target_record = child.record();
        let target = match target_record.class() {
            TypedClass::Atom => Some(EndpointTarget {
                id: crate::projection_identity_v1::projection_document_object_id_from_record_v1(
                    target_record,
                )?,
                kind: BondEndpointKindV1::Atom,
            }),
            TypedClass::CompactGroup => {
                let group = compact_group(child)?;
                target_record.attribute("id").map(|_| EndpointTarget {
                    id: group.id().clone(),
                    kind: BondEndpointKindV1::Group,
                })
            }
            TypedClass::MoleculeText => Some(EndpointTarget {
                id: crate::projection_identity_v1::projection_document_object_id_from_record_v1(
                    target_record,
                )?,
                kind: BondEndpointKindV1::MoleculeText,
            }),
            TypedClass::Query => Some(EndpointTarget {
                id: crate::projection_identity_v1::projection_document_object_id_from_record_v1(
                    target_record,
                )?,
                kind: BondEndpointKindV1::Query,
            }),
            _ => None,
        };
        if let (Some(source_id), Some(target)) = (target_record.attribute("id"), target) {
            endpoints.insert(source_id.to_owned(), target);
        }
    }
    Ok(endpoints)
}

fn atom(
    child: &TypedChild,
    molecule: &TypedRecord,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Result<AtomProjectionV1, ProjectionError> {
    let record = child.record();
    let point_record = record
        .children_of(TypedClass::Point)
        .next()
        .ok_or_else(|| ProjectionError::MissingPoint {
            context: context(record),
        })?;
    let position = point(point_record)?;
    let label_font = record
        .children_of(TypedClass::Font)
        .next()
        .map(|font| font_facts(font, issues))
        .transpose()?;
    let label_text = record
        .children_of(TypedClass::FormattedText)
        .next()
        .map(|text| RichTextV1::new(text.text_content()));
    let marks = atom_marks(molecule, record, position, issues);
    Ok(AtomProjectionV1::new(
        crate::projection_identity_v1::projection_document_object_id_from_record_v1(record)?,
        crate::projection_local_object_key_from_record_v1(record)?,
        record.attribute("id").map(str::to_owned),
        child.position(),
        record.attribute("name").map(str::to_owned),
        position,
        optional_scalar(record, "charge", issues),
        optional_scalar(record, "isotope", issues),
        optional_scalar(record, "explicit_hydrogens", issues),
        optional_scalar(record, "valency", issues),
        optional_scalar(record, "multiplicity", issues),
        optional_scalar(record, "free_sites", issues),
        optional_positive_integer(record, "number", issues),
        optional_visibility(record, "show_number", issues),
        marks,
        label_font,
        label_text,
        optional_visibility(record, "show", issues),
        optional_visibility(record, "hydrogens", issues),
        optional_transparent_color(record, "background-color", issues)?,
    ))
}

fn bond(
    child: &TypedChild,
    version: Option<&str>,
    endpoints: &HashMap<String, EndpointTarget>,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Result<BondProjectionV1, ProjectionError> {
    let record = child.record();
    let start = resolve_endpoint(record, "start", endpoints, issues)?;
    let end = resolve_endpoint(record, "end", endpoints, issues)?;
    let source_type = record.attribute("type").map(str::to_owned);
    let (order, style) = source_type
        .as_deref()
        .map(|token| bond_semantics(version, token))
        .unwrap_or((None, None));
    if source_type.is_some() && (order.is_none() || style.is_none()) {
        issues.push(projection_issue_from_record_v1(
            ProjectionIssueCodeV1::UnsupportedBondType,
            record,
            "bond type is retained but has no V1 normalized depiction",
        ));
    }
    let line_width = optional_positive(record, "line_width", issues)?;
    let bond_width = optional_signed_spacing(record, "bond_width", issues);
    let wedge_width = optional_positive(record, "wedge_width", issues)?;
    let center = optional_bool(record, "center", issues);
    let color = optional_color(record, "color", issues)?;
    let haworth_position = optional_haworth_position(record, issues);
    let condensed_hydroxymethyl = condensed_hydroxymethyl(record, source_type.as_deref(), issues);
    Ok(BondProjectionV1::new(
        crate::projection_identity_v1::projection_document_object_id_from_record_v1(record)?,
        crate::projection_local_object_key_from_record_v1(record)?,
        record.attribute("id").map(str::to_owned),
        child.position(),
        start,
        end,
        source_type,
        order,
        style,
        haworth_position,
        condensed_hydroxymethyl,
        line_width,
        bond_width,
        wedge_width,
        center,
        color,
    ))
}

fn condensed_hydroxymethyl(
    record: &TypedRecord,
    source_type: Option<&str>,
    issues: &mut Vec<ProjectionIssueV1>,
) -> bool {
    match record.attribute("condensed") {
        None => false,
        Some("hydroxymethyl") if source_type == Some("n1") => true,
        Some("hydroxymethyl") => {
            issues.push(projection_issue_from_record_v1(
                ProjectionIssueCodeV1::InvalidPresentationFact,
                record,
                "condensed=\"hydroxymethyl\" requires bond type n1",
            ));
            false
        }
        Some(_) => {
            issues.push(projection_issue_from_record_v1(
                ProjectionIssueCodeV1::InvalidPresentationFact,
                record,
                "condensed must be hydroxymethyl",
            ));
            false
        }
    }
}

fn resolve_endpoint(
    record: &TypedRecord,
    field: &'static str,
    endpoints: &HashMap<String, EndpointTarget>,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Result<BondEndpointV1, ProjectionError> {
    let Some(value) = record.attribute(field) else {
        issues.push(projection_issue_from_record_v1(
            ProjectionIssueCodeV1::MissingBondEndpoint,
            record,
            format!("required {field} endpoint is absent"),
        ));
        return Ok(BondEndpointV1::missing());
    };
    let Some(target) = endpoints.get(value) else {
        issues.push(projection_issue_from_record_v1(
            ProjectionIssueCodeV1::UnknownBondEndpoint,
            record,
            format!("{field} points at unknown ID {value:?}"),
        ));
        return Ok(BondEndpointV1::unknown(value.to_owned()));
    };
    if !matches!(
        target.kind,
        BondEndpointKindV1::Atom | BondEndpointKindV1::Group
    ) {
        issues.push(projection_issue_from_record_v1(
            ProjectionIssueCodeV1::UnsupportedBondEndpoint,
            record,
            format!("{field} points at {}", endpoint_kind_name(target.kind)),
        ));
    }
    BondEndpointV1::resolved(value.to_owned(), target.id.clone(), target.kind).ok_or_else(|| {
        ProjectionError::InvalidValue {
            context: context(record),
            field,
            value: "resolved endpoint has an unsupported target kind".to_owned(),
        }
    })
}

fn endpoint_kind_name(kind: BondEndpointKindV1) -> &'static str {
    match kind {
        BondEndpointKindV1::Atom => "atom",
        BondEndpointKindV1::Group => "group",
        BondEndpointKindV1::MoleculeText => "molecule text",
        BondEndpointKindV1::Query => "query",
        BondEndpointKindV1::Unknown => "unknown endpoint",
        BondEndpointKindV1::Missing => "missing endpoint",
    }
}

fn bond_semantics(version: Option<&str>, token: &str) -> (Option<BondOrder>, Option<BondStyle>) {
    if version == Some("0.8") {
        match token {
            "s" => return (Some(BondOrder::Single), Some(BondStyle::Normal)),
            "d" => return (Some(BondOrder::Double), Some(BondStyle::Normal)),
            _ => {}
        }
    }
    crate::project_source_bond_semantics(token)
}
#[cfg(test)]
mod bond_semantics_tests {
    use ferrum_core::{BondOrder, BondStyle};

    use super::bond_semantics;

    #[test]
    fn projection_preserves_current_source_semantics_beyond_authoring_vocabulary() {
        assert_eq!(
            bond_semantics(Some("26.08"), "b1"),
            (Some(BondOrder::Single), Some(BondStyle::Bold))
        );
        assert_eq!(
            bond_semantics(Some("26.08"), "d1"),
            (Some(BondOrder::Single), Some(BondStyle::Dashed))
        );
        assert_eq!(
            bond_semantics(Some("26.08"), "b2"),
            (Some(BondOrder::Double), Some(BondStyle::Bold))
        );
        assert_eq!(
            bond_semantics(Some("26.08"), "n0"),
            (Some(BondOrder::Other(0)), Some(BondStyle::Normal))
        );
    }
}
