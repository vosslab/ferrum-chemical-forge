//! Conversion between staged and committed session-operation outcomes.

use super::super::types::{PreparedChangedSessionTransition, SessionOperationOutcomeStaging};
use crate::session_operation::{
    AtomCreatedOutcome, BondCreatedOutcome, CatalogMoleculePlacementOutcome,
    CreatedPresentationRootOutcome, DirectBondOperationOutcome, ReactionCreatedOutcome,
    ReactionDefinitionDeletedOutcome, ReactionMembershipReplacedOutcome,
    ReactionOperationOutcomeStaging, SessionOperationOutcome,
};
use crate::{InterchangeRecordBatchInsertedOutcome, MoleculeInsertedOutcome};

pub(super) fn take_operation_outcome(
    changed: &mut PreparedChangedSessionTransition,
) -> SessionOperationOutcome {
    match changed
        .outcome
        .take()
        .expect("the consumed check established the changed outcome invariant")
    {
        SessionOperationOutcomeStaging::Standard => SessionOperationOutcome::Standard,
        SessionOperationOutcomeStaging::DirectBond(staging) => {
            SessionOperationOutcome::DirectBond(DirectBondOperationOutcome::new(
                staging.bond_document_object_id,
                staging.end_atom_document_object_id,
                staging.second_created_atom_document_object_id,
                staging.created_new_atom,
                staging.created_new_molecule,
            ))
        }
        SessionOperationOutcomeStaging::AtomCreated(identifier) => {
            SessionOperationOutcome::AtomCreated(AtomCreatedOutcome::new(identifier))
        }
        SessionOperationOutcomeStaging::BondCreated(identifier) => {
            SessionOperationOutcome::BondCreated(BondCreatedOutcome::new(identifier))
        }
        SessionOperationOutcomeStaging::MoleculeHydrogensMaterialized(result) => {
            SessionOperationOutcome::MoleculeHydrogensMaterialized(result)
        }
        SessionOperationOutcomeStaging::CompactGroupMaterialized(result) => {
            SessionOperationOutcome::CompactGroupMaterialized(result)
        }
        SessionOperationOutcomeStaging::MoleculeInserted {
            molecule_identifier,
            atom_identifiers,
            bond_identifiers,
        } => SessionOperationOutcome::MoleculeInserted(MoleculeInsertedOutcome::new(
            molecule_identifier,
            atom_identifiers,
            bond_identifiers,
        )),
        SessionOperationOutcomeStaging::InterchangeRecordBatchInserted(records) => {
            SessionOperationOutcome::InterchangeRecordBatchInserted(
                InterchangeRecordBatchInsertedOutcome::new(
                    records
                        .into_iter()
                        .map(
                            |(molecule_identifier, atom_identifiers, bond_identifiers)| {
                                MoleculeInsertedOutcome::new(
                                    molecule_identifier,
                                    atom_identifiers,
                                    bond_identifiers,
                                )
                            },
                        )
                        .collect(),
                ),
            )
        }
        SessionOperationOutcomeStaging::CatalogMoleculePlacement(staging) => {
            SessionOperationOutcome::CatalogMoleculePlacement(CatalogMoleculePlacementOutcome::new(
                staging.catalog_key,
                staging.anchor,
                staging.root_identifier,
            ))
        }
        SessionOperationOutcomeStaging::CreatedPresentationRoot(root, kind) => {
            SessionOperationOutcome::CreatedPresentationRoot(CreatedPresentationRootOutcome::new(
                root, kind,
            ))
        }
        SessionOperationOutcomeStaging::ReactionCreated(reaction_id) => {
            SessionOperationOutcome::ReactionCreated(ReactionCreatedOutcome::new(reaction_id))
        }
        SessionOperationOutcomeStaging::ReactionMembershipReplaced(reaction_id) => {
            SessionOperationOutcome::ReactionMembershipReplaced(
                ReactionMembershipReplacedOutcome::new(reaction_id),
            )
        }
        SessionOperationOutcomeStaging::ReactionDefinitionDeleted(reaction_id) => {
            SessionOperationOutcome::ReactionDefinitionDeleted(
                ReactionDefinitionDeletedOutcome::new(reaction_id),
            )
        }
    }
}

pub(super) fn stage_reaction_operation_outcome(
    outcome: Option<ReactionOperationOutcomeStaging>,
) -> SessionOperationOutcomeStaging {
    match outcome {
        None => SessionOperationOutcomeStaging::Standard,
        Some(ReactionOperationOutcomeStaging::Created(reaction_id)) => {
            SessionOperationOutcomeStaging::ReactionCreated(reaction_id)
        }
        Some(ReactionOperationOutcomeStaging::MembershipReplaced(reaction_id)) => {
            SessionOperationOutcomeStaging::ReactionMembershipReplaced(reaction_id)
        }
        Some(ReactionOperationOutcomeStaging::DefinitionDeleted(reaction_id)) => {
            SessionOperationOutcomeStaging::ReactionDefinitionDeleted(reaction_id)
        }
    }
}
