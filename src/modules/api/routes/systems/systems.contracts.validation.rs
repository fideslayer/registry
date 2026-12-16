use super::{ApprovalScope, PlanApproval, PrGateApproval, UpdateSystemRequest};

impl UpdateSystemRequest {
    /// Refuses `human_review` and parses the approval scope before any write.
    pub(crate) fn validated_approval_scope(
        &self,
    ) -> Result<Option<ApprovalScope>, crate::modules::api::service::ApiError> {
        PrGateApproval::refuse_human_review(self.pr_gate_approval)?;
        self.approval_scope.as_deref().map(ApprovalScope::parse).transpose()
    }
}

impl UpdateSystemRequest {
    /// Refuses `person` plan approval until a person can approve plans.
    pub(crate) fn validated_plan_approval(
        &self,
    ) -> Result<Option<PlanApproval>, crate::modules::api::service::ApiError> {
        if matches!(self.plan_approval, Some(PlanApproval::Person)) {
            return Err(crate::modules::api::service::ApiError::UnprocessableEntity(
                "person plan approval is coming soon".to_string(),
            ));
        }
        Ok(self.plan_approval)
    }
}

impl PrGateApproval {
    /// Refuses `human_review` until Auth Service returns the principal kind (#290).
    pub(crate) fn refuse_human_review(approval: Option<Self>) -> Result<(), crate::modules::api::service::ApiError> {
        if matches!(approval, Some(Self::HumanReview)) {
            return Err(crate::modules::api::service::ApiError::UnprocessableEntity(
                "human_review needs reviewer identity, see #290".to_string(),
            ));
        }
        Ok(())
    }
}
