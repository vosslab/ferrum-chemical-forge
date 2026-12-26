use super::model::validate_reaction_members;
use super::*;

/// Closed refusal vocabulary for semantic direct-reaction operations.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Error)]
pub enum ReactionOperationRefusalV1 {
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
pub struct CreateReactionV1 {
    members: Vec<(DirectReactionRoleV1, String)>,
}

impl CreateReactionV1 {
    pub(crate) fn new(
        members: Vec<(DirectReactionRoleV1, String)>,
    ) -> Result<Self, ReactionOperationRefusalV1> {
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
pub struct ReplaceReactionMembersV1 {
    reaction_id: String,
    members: Vec<(DirectReactionRoleV1, String)>,
}

impl ReplaceReactionMembersV1 {
    pub(crate) fn new(
        reaction_id: String,
        members: Vec<(DirectReactionRoleV1, String)>,
    ) -> Result<Self, ReactionOperationRefusalV1> {
        if reaction_id.trim().is_empty() {
            return Err(ReactionOperationRefusalV1::InvalidDefinition);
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
pub struct DeleteReactionV1 {
    reaction_id: String,
}

impl DeleteReactionV1 {
    pub(crate) fn new(reaction_id: String) -> Result<Self, ReactionOperationRefusalV1> {
        if reaction_id.trim().is_empty() {
            return Err(ReactionOperationRefusalV1::InvalidDefinition);
        }
        Ok(Self { reaction_id })
    }

    #[must_use]
    pub(crate) fn reaction_id(&self) -> &str {
        &self.reaction_id
    }
}
