// =============================================================================
// EH3D-DESIGN-EXPLORER - src/config.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of the library. Every tuned value is a line of the settings file; a missing line keeps the conservative default.

use crate::error::DexpError;

/// The settings.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// The most bytes an input file may have.
    pub max_file_bytes: u64,
    /// The most alternatives a file may hold or a sweep may produce.
    pub max_candidates: usize,
    /// The most criteria of a comparison.
    pub max_criteria: usize,
    /// Metrics that differ by no more than this fraction of the larger absolute value count as equal when judging domination (0: exact).
    pub equal_within: f64,
    /// The most operations, over all the branches, that a branches file may hold.
    pub max_branch_operations: usize,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            max_file_bytes: 16 * 1024 * 1024,
            max_candidates: 10_000,
            max_criteria: 64,
            equal_within: 0.0,
            max_branch_operations: 1_000_000,
        }
    }
}

impl Config {
    /// Parse a settings file (`key = value` lines, `#` comments).
    pub fn parse(text: &str) -> Result<Config, DexpError> {
        let mut config = Config::default();
        // the byte order mark that some editors of Windows put at the start of a UTF-8 file is not part of the text
        for (index, raw) in text
            .strip_prefix('\u{feff}')
            .unwrap_or(text)
            .lines()
            .enumerate()
        {
            let line = index + 1;
            let raw = raw.trim();
            if raw.is_empty() || raw.starts_with('#') {
                continue;
            }
            let (key, value) = raw
                .split_once('=')
                .ok_or(DexpError::ConfigSyntax { line })?;
            let (key, value) = (key.trim(), value.trim());
            let bad = || DexpError::ConfigBadValue {
                line,
                key: key.to_string(),
            };
            match key {
                "max_file_bytes" => {
                    let n: u64 = value.parse().map_err(|_| bad())?;
                    if n == 0 {
                        return Err(bad());
                    }
                    config.max_file_bytes = n;
                }
                "max_candidates" | "max_criteria" | "max_branch_operations" => {
                    let n: usize = value.parse().map_err(|_| bad())?;
                    if n == 0 {
                        return Err(bad());
                    }
                    if key == "max_candidates" {
                        config.max_candidates = n;
                    } else if key == "max_criteria" {
                        config.max_criteria = n;
                    } else {
                        config.max_branch_operations = n;
                    }
                }
                "equal_within" => {
                    let n: f64 = value.parse().map_err(|_| bad())?;
                    if !n.is_finite() || !(0.0..=0.5).contains(&n) {
                        return Err(bad());
                    }
                    config.equal_within = n;
                }
                _ => {
                    return Err(DexpError::ConfigUnknownKey {
                        line,
                        key: key.to_string(),
                    })
                }
            }
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_limit_of_bytes_above_zero_is_kept_and_a_negative_or_fractional_one_is_refused() {
        assert_eq!(
            Config::parse("max_file_bytes = 1\n")
                .unwrap()
                .max_file_bytes,
            1
        );
        for bad in [
            "max_file_bytes = -1\n",
            "max_file_bytes = 1.5\n",
            "max_file_bytes =\n",
        ] {
            assert!(
                matches!(
                    Config::parse(bad),
                    Err(DexpError::ConfigBadValue { line: 1, .. })
                ),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn defaults_are_exact() {
        assert_eq!(Config::parse("").unwrap().equal_within, 0.0);
    }

    #[test]
    fn lines_change_values_and_bad_lines_are_refused() {
        let c = Config::parse("max_candidates = 5\nequal_within = 0.01\n").unwrap();
        assert_eq!((c.max_candidates, c.equal_within), (5, 0.01));
        assert!(matches!(
            Config::parse("x\n"),
            Err(DexpError::ConfigSyntax { line: 1 })
        ));
        assert!(matches!(
            Config::parse("a = 1\n"),
            Err(DexpError::ConfigUnknownKey { line: 1, .. })
        ));
        for bad in [
            "max_candidates = 0\n",
            "max_file_bytes = 0\n",
            "equal_within = 0.9\n",
            "equal_within = nan\n",
            "max_criteria = x\n",
        ] {
            assert!(
                matches!(
                    Config::parse(bad),
                    Err(DexpError::ConfigBadValue { line: 1, .. })
                ),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn a_byte_order_mark_and_windows_line_ends_of_a_settings_file_are_read() {
        let c = Config::parse("\u{feff}max_criteria = 3\r\nequal_within = 0.01\r\n").unwrap();
        assert_eq!(c.max_criteria, 3);
        assert_eq!(c.equal_within, 0.01);
        assert_eq!(Config::parse("\u{feff}").unwrap(), Config::default());
        assert!(Config::parse("max_criteria = 3\n\u{feff}max_candidates = 4\n").is_err());
    }

    #[test]
    fn the_tolerance_of_equal_figures_is_accepted_from_zero_to_a_half_and_not_beyond() {
        for good in ["0", "0.0", "0.5", "1e-3", "+0.25"] {
            assert!(
                Config::parse(&format!("equal_within = {good}\n")).is_ok(),
                "{good}"
            );
        }
        for bad in ["-0.1", "0.51", "1", "nan", "inf", "-inf", "abc", ""] {
            assert!(
                matches!(
                    Config::parse(&format!("equal_within = {bad}\n")),
                    Err(DexpError::ConfigBadValue { line: 1, .. })
                ),
                "{bad:?}"
            );
        }
        for bad in [
            "max_candidates = 0\n",
            "max_criteria = -1\n",
            "max_candidates = 1.5\n",
            "= 1\n",
        ] {
            assert!(Config::parse(bad).is_err(), "{bad:?}");
        }
    }
}
