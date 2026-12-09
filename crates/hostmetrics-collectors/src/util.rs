//! Small helpers shared by the built-in collectors.

use std::ffi::OsStr;
use std::path::Path;

/// Clamps a percentage into `0.0..=100.0`, mapping NaN to zero.
pub(crate) fn percentage(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 100.0)
    } else {
        0.0
    }
}

/// Clamps a non-negative value, mapping NaN to zero.
pub(crate) fn non_negative(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

/// Clamps a non-negative `f64` value, mapping NaN and infinity to zero.
pub(crate) fn non_negative_f64(value: f64) -> f64 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

/// Converts an `OsStr` into an owned `String`, returning `None` when empty.
pub(crate) fn os_string(value: &OsStr) -> Option<String> {
    let value = value.to_string_lossy();
    if value.is_empty() {
        None
    } else {
        Some(value.into_owned())
    }
}

/// Converts a path into an owned `String`, returning `None` when empty.
pub(crate) fn path_string(value: &Path) -> Option<String> {
    if value.as_os_str().is_empty() {
        return None;
    }
    Some(value.to_string_lossy().into_owned())
}
