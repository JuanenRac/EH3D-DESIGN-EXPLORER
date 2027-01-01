// =============================================================================
// EH3D-DESIGN-EXPLORER - src/lib.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! EH3D-DESIGN-EXPLORER: compare alternatives of a design across several criteria.
//!
//! An alternative is a set of parameters and a set of metrics, and every metric names the tool and the version that produced it. The explorer does not
//! compute the metrics: it compares them. It never reduces the alternatives to one score and never names a single best one: it shows the non-dominated set
//! (the alternatives that no other beats on every criterion), says for every other alternative which one beats it, and shows the difference between two
//! alternatives as a list of parameters and metrics that changed. A parametric sweep is a plain grid in a fixed order, so the same specification always gives
//! the same alternatives.
//!
//! It never applies a change to a design and never creates or starts machine jobs.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod assemble;
pub mod branches;
pub mod cli;
pub mod config;
pub mod error;
pub mod explore;
pub mod history;
pub mod report;
pub mod simulation;
pub mod sweep;

pub use error::DexpError;

/// The stable code of a finding. Codes are never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Code {
    /// Two alternatives have the same name.
    DuplicateName,
    /// An alternative lacks the metric of a criterion, so it cannot be compared on it.
    MissingMetric,
    /// A metric names no tool and version as its source.
    NoSource,
    /// A number is not finite.
    NotFinite,
    /// An alternative has a figure for a criterion that the study does not declare (a typo in its name would otherwise leave the figure out of every comparison).
    UnknownCriterion,
    /// The name of an alternative is empty or only blanks.
    EmptyName,
    /// An alternative of a study that the sweep does not give.
    NotInSweep,
    /// An alternative the sweep gives that the study does not have.
    MissingFromStudy,
    /// An alternative whose parameters are not the ones the sweep gives it.
    ParameterDiffers,
    /// The study has no alternative, so nothing was compared.
    NoAlternatives,
}

impl Code {
    /// The text of the code, such as `PHOENIX-DEXP-001`.
    pub fn as_str(self) -> &'static str {
        match self {
            Code::DuplicateName => "PHOENIX-DEXP-001",
            Code::MissingMetric => "PHOENIX-DEXP-002",
            Code::NoSource => "PHOENIX-DEXP-003",
            Code::NotFinite => "PHOENIX-DEXP-004",
            Code::UnknownCriterion => "PHOENIX-DEXP-005",
            Code::EmptyName => "PHOENIX-DEXP-006",
            Code::NotInSweep => "PHOENIX-DEXP-007",
            Code::MissingFromStudy => "PHOENIX-DEXP-008",
            Code::ParameterDiffers => "PHOENIX-DEXP-009",
            Code::NoAlternatives => "PHOENIX-DEXP-010",
        }
    }
}
