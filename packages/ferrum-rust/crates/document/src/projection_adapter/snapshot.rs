//! Assemble document-level projection facts from an authoritative snapshot.

use std::collections::BTreeSet;

use ferrum_document_projection::{
    DocumentDirectRootKindV1, DocumentDirectRootV1, DocumentObjectIdV1,
    DocumentProjectionProvenanceV1, DocumentProjectionV1, DocumentProjectionV1Error,
    MoleculeProjectionV1, PresentationProjectionIssueV1, PresentationRootProjectionV1,
    ProjectionError,
};

use crate::{DocumentSnapshot, TypedClass, TypedDocument, TypedRecord};

use super::molecule::molecule;
use super::record_facts::drawing_standard;

/// Build one lower immutable projection from its sole authoritative snapshot.
pub(crate) fn document_projection_from_snapshot_v1(
    snapshot: &DocumentSnapshot,
) -> Result<DocumentProjectionV1, ProjectionError> {
    let document =
        TypedDocument::parse(snapshot.cdml()).map_err(|error| ProjectionError::InvalidValue {
            context: "document snapshot".to_owned(),
            field: "cdml",
            value: error.to_string(),
        })?;
    let mut issues = Vec::new();
    let mut persisted_standard = None;
    let mut molecules = Vec::new();
    let mut direct_roots = Vec::new();
    let mut presentation_roots = Vec::new();
    let mut presentation_issues = Vec::new();
    let presentation_context =
        crate::presentation_stack_projection_v1::PresentationProjectionContextV1::new(&document)?;
    let version = document.root().attribute("version");
    for child in document.root().typed_children() {
        match child.record().class() {
            TypedClass::Standard if persisted_standard.is_none() => {
                persisted_standard = Some(drawing_standard(child.record(), &mut issues)?);
            }
            TypedClass::Molecule => {
                let id = direct_root_id(child.record())?;
                molecules.push(molecule(child, version, &mut issues)?);
                direct_roots.push(DocumentDirectRootV1::new(
                    id,
                    child.position(),
                    DocumentDirectRootKindV1::Molecule,
                ));
            }
            class if crate::presentation_stack_projection_v1::is_presentation_class_v1(class) => {
                let target =
                    crate::presentation_stack_projection_v1::presentation_target_from_child_v1(
                        child,
                    )?;
                let issue_start = presentation_issues.len();
                match presentation_context.project_root(child, &mut presentation_issues)? {
                    Some(root) => {
                        direct_roots.push(DocumentDirectRootV1::new(
                            target.document_object_id().clone(),
                            child.position(),
                            DocumentDirectRootKindV1::Presentation(target.record_kind()),
                        ));
                        presentation_roots.push(root);
                    }
                    None => {
                        let issue = presentation_issues[issue_start..]
                            .iter()
                            .rev()
                            .find(|issue| issue.target() == &target)
                            .ok_or_else(|| ProjectionError::InvalidValue {
                                context: child.record().path().to_string(),
                                field: "presentation projection",
                                value: "rejected presentation has no target issue".to_owned(),
                            })?;
                        direct_roots.push(DocumentDirectRootV1::new(
                            target.document_object_id().clone(),
                            child.position(),
                            DocumentDirectRootKindV1::RejectedPresentation(issue.code()),
                        ));
                    }
                }
            }
            _ => {}
        }
    }
    let provenance = DocumentProjectionProvenanceV1::new(
        snapshot.revision(),
        *snapshot.digest(),
        snapshot.is_dirty(),
    );
    let paper_layout = crate::paper_properties_v1::paper_layout_from_snapshot(&document, snapshot);
    validate_direct_root_payloads(
        &direct_roots,
        &molecules,
        &presentation_roots,
        &presentation_issues,
    )?;
    let presentation_stack =
        presentation_context.into_stack(snapshot, presentation_roots, presentation_issues)?;
    DocumentProjectionV1::try_new(
        provenance,
        persisted_standard,
        paper_layout,
        molecules,
        direct_roots,
        presentation_stack,
        issues,
    )
    .map_err(projection_aggregate_error)
}

fn direct_root_id(record: &TypedRecord) -> Result<DocumentObjectIdV1, ProjectionError> {
    crate::projection_identity_v1::projection_document_object_id_from_record_v1(record)
}

fn validate_direct_root_payloads(
    direct_roots: &[DocumentDirectRootV1],
    molecules: &[MoleculeProjectionV1],
    presentation_roots: &[PresentationRootProjectionV1],
    presentation_issues: &[PresentationProjectionIssueV1],
) -> Result<(), ProjectionError> {
    let direct_ids = direct_roots
        .iter()
        .map(|root| root.document_object_id().as_str())
        .collect::<BTreeSet<_>>();
    for molecule in molecules {
        require_direct_root(
            &direct_ids,
            molecule.document_object_id(),
            "molecule payload",
        )?;
    }
    for root in presentation_roots {
        require_direct_root(
            &direct_ids,
            root.target().document_object_id(),
            "presentation payload",
        )?;
    }
    for issue in presentation_issues {
        require_direct_root(
            &direct_ids,
            issue.target().document_object_id(),
            "presentation issue",
        )?;
    }
    for root in direct_roots {
        let id = root.document_object_id();
        let has_payload = match root.kind() {
            DocumentDirectRootKindV1::Molecule => molecules
                .iter()
                .any(|molecule| molecule.document_object_id() == id),
            DocumentDirectRootKindV1::Presentation(kind) => presentation_roots.iter().any(|root| {
                root.target().document_object_id() == id && root.target().record_kind() == kind
            }),
            DocumentDirectRootKindV1::RejectedPresentation(code) => {
                presentation_issues
                    .iter()
                    .any(|issue| issue.target().document_object_id() == id && issue.code() == code)
                    && !presentation_roots
                        .iter()
                        .any(|root| root.target().document_object_id() == id)
            }
        };
        if !has_payload {
            return Err(ProjectionError::InvalidValue {
                context: id.as_str().to_owned(),
                field: "document direct root",
                value: "direct root has no corresponding payload".to_owned(),
            });
        }
    }
    Ok(())
}

fn require_direct_root(
    direct_ids: &BTreeSet<&str>,
    id: &DocumentObjectIdV1,
    payload: &'static str,
) -> Result<(), ProjectionError> {
    if direct_ids.contains(id.as_str()) {
        return Ok(());
    }
    Err(ProjectionError::InvalidValue {
        context: id.as_str().to_owned(),
        field: "document direct root",
        value: format!("{payload} has no direct root"),
    })
}

fn projection_aggregate_error(source: DocumentProjectionV1Error) -> ProjectionError {
    ProjectionError::InvalidValue {
        context: "document snapshot".to_owned(),
        field: "projection provenance",
        value: source.to_string(),
    }
}
