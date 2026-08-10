use std::error::Error;

use nativeinfer_core::portable::ValidatedPortablePath;
use nativeinfer_spike_contract::{EvidenceError, SafeToken};

fn main() {
    let path_error = match ValidatedPortablePath::parse("C:/private") {
        Ok(_) => return,
        Err(error) => error,
    };
    let _ = Error::source(&path_error);
    let _ = path_error.kind;
    let _ = path_error.input();
    let _ = path_error.path();
    let _ = path_error.segment();
    let _ = path_error.native_source();
    let _ = path_error.detail();

    let primitive_error = match SafeToken::parse("private/value") {
        Ok(_) => return,
        Err(error) => error,
    };
    let _ = Error::source(&primitive_error);
    let _ = primitive_error.input();
    let _ = primitive_error.path();
    let _ = primitive_error.value();
    let _ = primitive_error.native_source();
    let _ = primitive_error.detail();
}

fn reject_evidence_error_detail(error: &EvidenceError) {
    let _ = Error::source(error);
    let _ = &error.code;
    let _ = &error.summary;
    let _ = &error.pointer;
    let _ = error.input();
    let _ = error.path();
    let _ = error.value();
    let _ = error.native_source();
    let _ = error.detail();
    let _ = error.diagnostic();
}
