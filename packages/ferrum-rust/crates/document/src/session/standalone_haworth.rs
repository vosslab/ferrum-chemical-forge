use super::*;
use crate::{
    CreateHaworthMolecule, SessionOperation, SessionOperationTransitionRequest,
    TransitionAuthorization,
};
use ferrum_domain::haworth::StandaloneDGlucoseHaworthRecipeV1;

impl DocumentSession {
    /// Resolve one standalone D-glucose recipe into generic transition authority.
    pub fn resolve_standalone_haworth_transition_v1(
        &self,
        expected_revision: u64,
        recipe: StandaloneDGlucoseHaworthRecipeV1,
        anchor: Point3V1,
    ) -> Result<SessionOperationTransitionRequest, DocumentSessionError> {
        self.require_current(expected_revision)?;
        Ok(SessionOperationTransitionRequest::new(
            expected_revision,
            SessionOperation::CreateHaworthMolecule(CreateHaworthMolecule::standalone_d_glucose(
                recipe, anchor,
            )),
            TransitionAuthorization::authoring_capability(self.issue_authoring_capability_v1()),
        ))
    }
}
