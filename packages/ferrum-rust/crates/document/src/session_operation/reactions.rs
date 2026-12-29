use super::model::validate_reaction_members;
use super::*;

/// Closed refusal vocabulary for semantic direct-reaction operations.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Error)]
pub enum ReactionOperationRefusal {
    /// The member list needs at least one reactant, one product, and exactly one arrow.
    #[error("reaction requires nonempty reactant and product members")]
    MissingRequiredMembers,
    /// At least one member reference has an empty or whitespace-only identifier.
    #[error("reaction member identifiers must be nonempty")]
    EmptyMemberIdentifier,
    /// A member occurs more than once in the requested reaction definition.
    #[error("reaction members must be unique")]
    DuplicateMember,
    /// At least one member does not resolve to a direct document root.
    #[error("reaction member does not exist")]
    MissingMember,
    /// A referenced root cannot serve the requested reaction role.
    #[error("reaction member has the wrong direct-root kind")]
    WrongMemberKind,
    /// A member is already assigned to another direct reaction.
    #[error("reaction member already belongs to another reaction")]
    CrossReactionReuse,
    /// The operation targets a missing or non-strict reaction definition.
    #[error("reaction definition is missing or not strict")]
    InvalidDefinition,
}

/// Semantic request to create one direct reaction with document-owned ID allocation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreateReaction {
    members: Vec<(DirectReactionRoleV1, String)>,
}

impl CreateReaction {
    pub(crate) fn new(
        members: Vec<(DirectReactionRoleV1, String)>,
    ) -> Result<Self, ReactionOperationRefusal> {
        validate_reaction_members(&members)?;
        Ok(Self { members })
    }

    #[must_use]
    pub(crate) fn members(&self) -> &[(DirectReactionRoleV1, String)] {
        &self.members
    }
}

/// Semantic request to replace all typed members of one strict direct reaction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReplaceReactionMembers {
    reaction_id: String,
    members: Vec<(DirectReactionRoleV1, String)>,
}

impl ReplaceReactionMembers {
    pub(crate) fn new(
        reaction_id: String,
        members: Vec<(DirectReactionRoleV1, String)>,
    ) -> Result<Self, ReactionOperationRefusal> {
        if reaction_id.trim().is_empty() {
            return Err(ReactionOperationRefusal::InvalidDefinition);
        }
        validate_reaction_members(&members)?;
        Ok(Self {
            reaction_id,
            members,
        })
    }

    #[must_use]
    pub(crate) fn reaction_id(&self) -> &str {
        &self.reaction_id
    }

    #[must_use]
    pub(crate) fn members(&self) -> &[(DirectReactionRoleV1, String)] {
        &self.members
    }
}

/// Semantic request to delete one strict direct reaction definition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeleteReaction {
    reaction_id: String,
}

impl DeleteReaction {
    pub(crate) fn new(reaction_id: String) -> Result<Self, ReactionOperationRefusal> {
        if reaction_id.trim().is_empty() {
            return Err(ReactionOperationRefusal::InvalidDefinition);
        }
        Ok(Self { reaction_id })
    }

    #[must_use]
    pub(crate) fn reaction_id(&self) -> &str {
        &self.reaction_id
    }
}
