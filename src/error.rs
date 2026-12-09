// =============================================================================
// EH3D-DESIGN-EXPLORER - src/error.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The typed errors of the library. Nothing panics on bad input: every refusal is one of these.

use std::path::PathBuf;

impl DexpError {
    /// The stable code of a sweep list with a repeated value.
    pub const REPEATED_VALUE_CODE: &'static str = "PHOENIX-DEXP-101";

    /// The stable code of the error, when it has one.
    pub fn code(&self) -> Option<&'static str> {
        match self {
            DexpError::RepeatedValue { .. } => Some(Self::REPEATED_VALUE_CODE),
            _ => None,
        }
    }
}

/// Everything that can go wrong while reading input or exploring.
#[derive(Debug, thiserror::Error)]
pub enum DexpError {
    /// The configuration has a line that is not `key = value`.
    #[error("configuration line {line}: expected `key = value`")]
    ConfigSyntax {
        /// 1-based line number.
        line: usize,
    },
    /// The configuration names a key this version does not know.
    #[error("configuration line {line}: unknown key `{key}`")]
    ConfigUnknownKey {
        /// 1-based line number.
        line: usize,
        /// The key as written.
        key: String,
    },
    /// The configuration value cannot be used.
    #[error("configuration line {line}: bad value for `{key}`")]
    ConfigBadValue {
        /// 1-based line number.
        line: usize,
        /// The key as written.
        key: String,
    },
    /// The input is not valid JSON of the expected shape.
    #[error("the input cannot be read: {0}")]
    BadJson(String),
    /// The input is well formed but cannot be used.
    #[error("{0}")]
    BadInput(String),
    /// A list of a sweep names the same value more than once, which would make alternatives that differ only in their names.
    #[error(
        "{}: parameter `{parameter}`: the value {value} is listed more than once",
        DexpError::REPEATED_VALUE_CODE
    )]
    RepeatedValue {
        /// The parameter whose values repeat.
        parameter: String,
        /// The value that is listed more than once.
        value: f64,
    },
    /// A bound of the configuration was exceeded.
    #[error("limit exceeded: {what}")]
    TooLarge {
        /// Which bound.
        what: &'static str,
    },
    /// A file could not be read.
    #[error("cannot read {path}: {source}")]
    Io {
        /// The path that failed (as given by the caller).
        path: PathBuf,
        /// The operating system error.
        #[source]
        source: std::io::Error,
    },
}
