use std::fmt;

/// Closed, redacted evidence validation failure.
pub struct EvidenceError {
    code: &'static str,
    summary: &'static str,
    pointer: String,
}

impl EvidenceError {
    /// Returns the stable machine-readable error code.
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// Returns the fixed public summary.
    pub fn summary(&self) -> &'static str {
        self.summary
    }

    /// Returns the schema-owned safe pointer.
    pub fn pointer(&self) -> &str {
        &self.pointer
    }
}

impl fmt::Debug for EvidenceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("EvidenceError")
            .field("code", &self.code)
            .field("summary", &self.summary)
            .field("pointer", &self.pointer)
            .finish()
    }
}

impl fmt::Display for EvidenceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.summary)
    }
}

impl std::error::Error for EvidenceError {}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::EvidenceError;

    #[test]
    fn evidence_error_exposes_only_its_selected_safe_triple() {
        let error = EvidenceError {
            code: "evidence.invalid_value",
            summary: "evidence value is invalid",
            pointer: "/field".to_owned(),
        };

        let code: &'static str = error.code();
        let summary: &'static str = error.summary();
        let pointer: &str = error.pointer();
        assert_eq!(code, "evidence.invalid_value");
        assert_eq!(summary, "evidence value is invalid");
        assert_eq!(pointer, "/field");
        assert_eq!(error.to_string(), "evidence value is invalid");
        assert_eq!(
            format!("{error:?}"),
            "EvidenceError { code: \"evidence.invalid_value\", summary: \"evidence value is invalid\", pointer: \"/field\" }"
        );
        assert!(Error::source(&error).is_none());
    }
}
