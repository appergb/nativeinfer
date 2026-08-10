use std::fmt::{Debug, Display};
use std::ops::Deref;

use nativeinfer_core::portable::{PortablePathIdentityKey, ValidatedPortablePath};
use nativeinfer_spike_contract::PortableRelativeRef;

fn main() {
    let path = match ValidatedPortablePath::parse("a/b") {
        Ok(value) => value,
        Err(_) => return,
    };
    reject_identity_traits(path.identity_key());
    let _ = owned_from_path(&path);

    let evidence = match PortableRelativeRef::parse("a/b") {
        Ok(value) => value,
        Err(_) => return,
    };
    let _ = owned_from_evidence(&evidence);
}

fn reject_identity_traits(value: &PortablePathIdentityKey) {
    needs_clone(value);
    needs_copy(value);
    needs_debug(value);
    needs_display(value);
    needs_serialize(value);
    needs_as_ref(value);
    needs_deref(value);
    needs_deserialize::<PortablePathIdentityKey>();
    needs_from::<PortablePathIdentityKey>();
    needs_try_from::<PortablePathIdentityKey>();
    let _ = value.as_str();
    let _ = value.to_path();
}

fn owned_from_path(path: &ValidatedPortablePath) -> PortablePathIdentityKey {
    path.identity_key()
}

fn owned_from_evidence(path: &PortableRelativeRef) -> PortablePathIdentityKey {
    path.identity_key()
}

fn needs_clone<T: Clone>(_: &T) {}
fn needs_copy<T: Copy>(_: &T) {}
fn needs_debug<T: Debug>(_: &T) {}
fn needs_display<T: Display>(_: &T) {}
fn needs_serialize<T: serde::Serialize>(_: &T) {}
fn needs_deserialize<T: for<'de> serde::Deserialize<'de>>() {}
fn needs_as_ref<T: AsRef<str>>(_: &T) {}
fn needs_deref<T: Deref<Target = str>>(_: &T) {}
fn needs_from<T: From<String>>() {}
fn needs_try_from<T: TryFrom<String>>() {}
