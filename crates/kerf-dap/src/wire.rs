// Copyright (c) 2026 Ivan Tugay
// SPDX-License-Identifier: GPL-3.0-or-later OR LicenseRef-kerf-Royalty-Free
// Licensed under GPL-3.0 or later, or under the royalty-free licence in LICENSE-ROYALTY-FREE.md

//! Lenient reads of an adapter's JSON: a missing or odd field is empty, never
//! a failure, because adapters differ and one bad field must not end a session.

use serde_json::Value;

pub(crate) fn array(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

pub(crate) fn flag(value: &Value) -> bool {
    value.as_bool().unwrap_or_default()
}

pub(crate) fn int(value: &Value) -> i64 {
    value.as_i64().unwrap_or_default()
}

/// A 1-based line; adapters send 0 for a frame without one.
pub(crate) fn line(value: &Value) -> Option<u32> {
    value
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| *n > 0)
}

/// A string cut to at most `cap` bytes at a character boundary.
pub(crate) fn text(value: &Value, cap: usize) -> String {
    let text = value.as_str().unwrap_or_default();
    text[..text.floor_char_boundary(cap)].to_owned()
}
