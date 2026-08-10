use std::fmt;

/// Closed, redacted evidence validation failure.
pub struct EvidenceError {
    code: &'static str,
    summary: &'static str,
    pointer: ErrorPointer,
}

enum ErrorPointer {
    Static(&'static str),
    Owned(String),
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
        match &self.pointer {
            ErrorPointer::Static(pointer) => pointer,
            ErrorPointer::Owned(pointer) => pointer,
        }
    }

    pub(crate) const fn fixed(
        code: &'static str,
        summary: &'static str,
        pointer: &'static str,
    ) -> Self {
        Self {
            code,
            summary,
            pointer: ErrorPointer::Static(pointer),
        }
    }

    pub(crate) fn owned(code: &'static str, summary: &'static str, pointer: String) -> Self {
        Self {
            code,
            summary,
            pointer: ErrorPointer::Owned(pointer),
        }
    }
}

impl fmt::Debug for EvidenceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("EvidenceError")
            .field("code", &self.code)
            .field("summary", &self.summary)
            .field("pointer", &self.pointer())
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

    use super::{ErrorPointer, EvidenceError};

    #[test]
    fn evidence_error_exposes_only_its_selected_safe_triple() {
        let error = EvidenceError {
            code: "evidence.invalid_value",
            summary: "evidence value is invalid",
            pointer: ErrorPointer::Owned("/field".to_owned()),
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
