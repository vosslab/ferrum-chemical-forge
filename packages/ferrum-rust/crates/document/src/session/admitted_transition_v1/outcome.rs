//! Conversion between staged and committed session-operation outcomes.

use super::super::types::{PreparedChangedSessionTransitionV1, SessionOperationOutcomeStagingV1};
use crate::session_operation::{
    AtomCreatedOutcomeV1, BondCreatedOutcomeV1, CatalogMoleculePlacementOutcomeV1,
    CreatedPresentationRootOutcomeV1, DirectBondOperationOutcomeV1, ReactionCreatedOutcomeV1,
    ReactionDefinitionDeletedOutcomeV1, ReactionMembershipReplacedOutcomeV1,
    ReactionOperationOutcomeStagingV1, SessionOperationOutcomeV1,
};
use crate::{InterchangeRecordBatchInsertedOutcomeV1, MoleculeInsertedOutcomeV1};

pub(super) fn take_operation_outcome(
    changed: &mut PreparedChangedSessionTransitionV1,
) -> SessionOperationOutcomeV1 {
    match changed
        .outcome
        .take()
        .expect("the consumed check established the changed outcome invariant")
    {
        SessionOperationOutcomeStagingV1::Standard => SessionOperationOutcomeV1::Standard,
        SessionOperationOutcomeStagingV1::DirectBondV1(staging) => {
            SessionOperationOutcomeV1::DirectBondV1(DirectBondOperationOutcomeV1::new(
                staging.bond_document_object_id,
                staging.end_atom_document_object_id,
                staging.second_created_atom_document_object_id,
                staging.created_new_atom,
                staging.created_new_molecule,
            ))
        }
        SessionOperationOutcomeStagingV1::AtomCreatedV1(identifier) => {
            SessionOperationOutcomeV1::AtomCreatedV1(AtomCreatedOutcomeV1::new(identifier))
        }
        SessionOperationOutcomeStagingV1::BondCreatedV1(identifier) => {
            SessionOperationOutcomeV1::BondCreatedV1(BondCreatedOutcomeV1::new(identifier))
        }
        SessionOperationOutcomeStagingV1::MoleculeHydrogensMaterializedV1(result) => {
            SessionOperationOutcomeV1::MoleculeHydrogensMaterializedV1(result)
        }
        SessionOperationOutcomeStagingV1::CompactGroupMaterializedV1(result) => {
            SessionOperationOutcomeV1::CompactGroupMaterializedV1(result)
        }
        SessionOperationOutcomeStagingV1::MoleculeInsertedV1 {
            molecule_identifier,
            atom_identifiers,
            bond_identifiers,
        } => SessionOperationOutcomeV1::MoleculeInsertedV1(MoleculeInsertedOutcomeV1::new(
            molecule_identifier,
            atom_identifiers,
            bond_identifiers,
        )),
        SessionOperationOutcomeStagingV1::InterchangeRecordBatchInsertedV1(records) => {
            SessionOperationOutcomeV1::InterchangeRecordBatchInsertedV1(
                InterchangeRecordBatchInsertedOutcomeV1::new(
                    records
                        .into_iter()
                        .map(
                            |(molecule_identifier, atom_identifiers, bond_identifiers)| {
                                MoleculeInsertedOutcomeV1::new(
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
        SessionOperationOutcomeStagingV1::CatalogMoleculePlacementV1(staging) => {
            SessionOperationOutcomeV1::CatalogMoleculePlacementV1(
                CatalogMoleculePlacementOutcomeV1::new(
                    staging.catalog_key,
                    staging.anchor,
                    staging.root_identifier,
                ),
            )
        }
        SessionOperationOutcomeStagingV1::CreatedPresentationRootV1(root, kind) => {
            SessionOperationOutcomeV1::CreatedPresentationRootV1(
                CreatedPresentationRootOutcomeV1::new(root, kind),
            )
        }
        SessionOperationOutcomeStagingV1::ReactionCreatedV1(reaction_id) => {
            SessionOperationOutcomeV1::ReactionCreatedV1(ReactionCreatedOutcomeV1::new(reaction_id))
        }
        SessionOperationOutcomeStagingV1::ReactionMembershipReplacedV1(reaction_id) => {
            SessionOperationOutcomeV1::ReactionMembershipReplacedV1(
                ReactionMembershipReplacedOutcomeV1::new(reaction_id),
            )
        }
        SessionOperationOutcomeStagingV1::ReactionDefinitionDeletedV1(reaction_id) => {
            SessionOperationOutcomeV1::ReactionDefinitionDeletedV1(
                ReactionDefinitionDeletedOutcomeV1::new(reaction_id),
            )
        }
    }
}

pub(super) fn stage_reaction_operation_outcome(
    outcome: Option<ReactionOperationOutcomeStagingV1>,
) -> SessionOperationOutcomeStagingV1 {
    match outcome {
        None => SessionOperationOutcomeStagingV1::Standard,
        Some(ReactionOperationOutcomeStagingV1::ReactionCreatedV1(reaction_id)) => {
            SessionOperationOutcomeStagingV1::ReactionCreatedV1(reaction_id)
        }
        Some(ReactionOperationOutcomeStagingV1::ReactionMembershipReplacedV1(reaction_id)) => {
            SessionOperationOutcomeStagingV1::ReactionMembershipReplacedV1(reaction_id)
        }
        Some(ReactionOperationOutcomeStagingV1::ReactionDefinitionDeletedV1(reaction_id)) => {
            SessionOperationOutcomeStagingV1::ReactionDefinitionDeletedV1(reaction_id)
        }
    }
}
