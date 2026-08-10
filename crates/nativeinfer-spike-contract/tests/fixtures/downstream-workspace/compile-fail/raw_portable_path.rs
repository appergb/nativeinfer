use nativeinfer_core::portable::{
    PortablePathIdentityKey, ValidatedPortablePath, ValidatedPortablePathSegment,
};

#[cfg(not(feature = "raw-portable-privacy"))]
fn main() {
    takes_path(String::from("a/b"));
    takes_segment("segment");
}

#[cfg(feature = "raw-portable-privacy")]
fn main() {
    let identity_key = PortablePathIdentityKey {
        folded_spelling: String::new(),
    };
    let _ = ValidatedPortablePath {
        spelling: String::new(),
        identity_key,
    };
    let _ = ValidatedPortablePathSegment {
        spelling: String::new(),
    };
}

fn takes_path(_: ValidatedPortablePath) {}
fn takes_segment(_: ValidatedPortablePathSegment) {}
