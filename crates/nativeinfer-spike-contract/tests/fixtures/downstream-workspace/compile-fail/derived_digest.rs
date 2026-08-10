use nativeinfer_spike_contract::{
    BuildRecipeOption, ExecutionArtifactIdentityDraft, ExecutionArtifactOwner, ImmutableRevision,
    InvocationRecordDraft, SafeReferenceId, SafeToken, SanitizedBuildRecipeDraft,
    SanitizedInvocationDraft, SelectedExecutionArtifact, Sha256Digest,
};

fn inject_canonical_recipe_digest(
    recipe_template_id: SafeReferenceId,
    recipe_template_revision: ImmutableRevision,
    input_artifact_content_set_sha256s: Vec<Sha256Digest>,
    options: Vec<BuildRecipeOption>,
    canonical_recipe_sha256: Sha256Digest,
) {
    let _ = SanitizedBuildRecipeDraft {
        recipe_template_id,
        recipe_template_revision,
        input_artifact_content_set_sha256s,
        options,
        canonical_recipe_sha256,
    };
}

fn inject_selected_artifact_set_digest(
    owner: ExecutionArtifactOwner,
    execution_format_id: SafeToken,
    relevant_quantization_id: SafeToken,
    selected_artifacts: Vec<SelectedExecutionArtifact>,
    selected_artifact_content_set_sha256: Sha256Digest,
) {
    let _ = ExecutionArtifactIdentityDraft {
        owner,
        execution_format_id,
        relevant_quantization_id,
        selected_artifacts,
        selected_artifact_content_set_sha256,
    };
}

fn inject_sanitized_invocation_digest(
    invocation: SanitizedInvocationDraft,
    sanitized_invocation_sha256: Sha256Digest,
) {
    let _ = InvocationRecordDraft {
        invocation,
        sanitized_invocation_sha256,
    };
}

fn main() {}
