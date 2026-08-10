use std::fmt::{Debug, Display};
use std::hash::Hash;
use std::ops::Deref;

use nativeinfer_core::portable::{ValidatedPortablePath, ValidatedPortablePathSegment};

fn main() {
    let path = match ValidatedPortablePath::parse("a/b") {
        Ok(value) => value,
        Err(_) => return,
    };
    reject_path_traits(&path);

    let segment = match ValidatedPortablePathSegment::parse("segment") {
        Ok(value) => value,
        Err(_) => return,
    };
    reject_segment_traits(&segment);
}

fn reject_path_traits(value: &ValidatedPortablePath) {
    needs_clone(value);
    needs_copy(value);
    needs_debug(value);
    needs_display(value);
    needs_serialize(value);
    needs_as_ref(value);
    needs_deref(value);
    needs_eq(value);
    needs_ord(value);
    needs_hash(value);
    needs_deserialize::<ValidatedPortablePath>();
    needs_from::<ValidatedPortablePath>();
    needs_try_from::<ValidatedPortablePath>();
}

fn reject_segment_traits(value: &ValidatedPortablePathSegment) {
    needs_clone(value);
    needs_copy(value);
    needs_debug(value);
    needs_display(value);
    needs_serialize(value);
    needs_as_ref(value);
    needs_deref(value);
    needs_eq(value);
    needs_ord(value);
    needs_hash(value);
    needs_deserialize::<ValidatedPortablePathSegment>();
    needs_from::<ValidatedPortablePathSegment>();
    needs_try_from::<ValidatedPortablePathSegment>();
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
fn needs_eq<T: Eq>(_: &T) {}
fn needs_ord<T: Ord>(_: &T) {}
fn needs_hash<T: Hash>(_: &T) {}
