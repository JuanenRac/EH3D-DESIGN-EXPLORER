// =============================================================================
// EH3D-DESIGN-EXPLORER - src/sweep.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parametric sweep: a plain grid. Parameters are taken in the order of their names and their values in the order given, the last parameter
//! changing fastest, so the same specification always gives the same alternatives in the same order. There is no randomness.

use crate::config::Config;
use crate::error::DexpError;
use crate::explore::unique_map;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The values of one parameter: a list or a range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Values {
    /// The values, in this order.
    List(Vec<f64>),
    /// `start`, `start + step`, ... up to and including `stop`.
    Range {
        /// The first value.
        start: f64,
        /// The last value allowed.
        stop: f64,
        /// The step, above zero.
        step: f64,
    },
}

/// The specification of a sweep.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SweepSpec {
    /// The prefix of the names of the alternatives (`<prefix>0001`, ...).
    pub prefix: String,
    /// The parameters, with the unit in the name.
    #[serde(deserialize_with = "unique_map")]
    pub parameters: BTreeMap<String, Values>,
}

/// One alternative of the sweep: a name and its parameters.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Generated {
    /// The name.
    pub name: String,
    /// The parameters.
    pub parameters: BTreeMap<String, f64>,
}

impl SweepSpec {
    /// Read a specification from JSON: an object, with no field the format does not know and no parameter written twice.
    pub fn from_json(text: &str) -> Result<SweepSpec, DexpError> {
        // the byte order mark that some editors of Windows put at the start of a UTF-8 file is not part of the text
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if !text.trim_start().starts_with('{') {
            return Err(DexpError::BadJson("a JSON object was expected".into()));
        }
        serde_json::from_str(text).map_err(|e| DexpError::BadJson(e.to_string()))
    }
}

/// The number of decimals a number is written with.
fn decimals(v: f64) -> usize {
    format!("{v}")
        .split_once('.')
        .map_or(0, |(_, after)| after.len())
}

/// `v` with `places` decimals; a number written with more than 12 decimals is no decimal figure of a person and stays as it is.
fn rounded(v: f64, places: usize) -> f64 {
    if places > 12 {
        return v;
    }
    format!("{v:.places$}").parse().unwrap_or(v)
}

impl Values {
    fn expand(&self, name: &str, config: &Config) -> Result<Vec<f64>, DexpError> {
        let bad = |what: &str| DexpError::BadInput(format!("parameter `{name}`: {what}"));
        let values = match self {
            Values::List(v) => v.clone(),
            Values::Range { start, stop, step } => {
                if !start.is_finite()
                    || !stop.is_finite()
                    || !step.is_finite()
                    || *step <= 0.0
                    || stop < start
                {
                    return Err(bad(
                        "a range needs finite numbers, a step above zero and stop not below start",
                    ));
                }
                let count = ((stop - start) / step * (1.0 + 1e-12)).floor() + 1.0;
                if count > config.max_candidates as f64 {
                    return Err(DexpError::TooLarge {
                        what: "alternatives of the sweep",
                    });
                }
                // `start + i * step` can land a hair above `stop` (0.1 * 3 is 0.30000000000000004): the range goes up to `stop`, not past it
                // and the values have no more decimals than the start and the step, so 0 to 0.9 by 0.3 gives 0.9 and not 0.8999999999999999
                let places = decimals(*start).max(decimals(*step));
                (0..count as usize)
                    .map(|i| rounded(start + i as f64 * step, places).min(*stop))
                    .collect()
            }
        };
        if values.is_empty() {
            return Err(bad("no values"));
        }
        if values.iter().any(|v| !v.is_finite()) {
            return Err(bad("a value is not finite"));
        }
        // a value listed twice would make alternatives that differ only in their names; 0 and -0 are the same value
        let mut seen = std::collections::HashSet::with_capacity(values.len());
        for v in &values {
            if !seen.insert((v + 0.0).to_bits()) {
                return Err(DexpError::RepeatedValue {
                    parameter: name.to_string(),
                    value: *v,
                });
            }
        }
        Ok(values)
    }
}

/// The grid of a specification.
pub fn expand(spec: &SweepSpec, config: &Config) -> Result<Vec<Generated>, DexpError> {
    if spec.prefix.trim().is_empty() {
        return Err(DexpError::BadInput(
            "the prefix of the names is empty".into(),
        ));
    }
    if spec.parameters.is_empty() {
        return Err(DexpError::BadInput("the sweep has no parameters".into()));
    }
    let mut axes: Vec<(&String, Vec<f64>)> = Vec::new();
    let mut total: usize = 1;
    for (name, values) in &spec.parameters {
        let v = values.expand(name, config)?;
        total = total
            .checked_mul(v.len())
            .filter(|t| *t <= config.max_candidates)
            .ok_or(DexpError::TooLarge {
                what: "alternatives of the sweep",
            })?;
        axes.push((name, v));
    }
    let width = total.to_string().len().max(4);
    let mut out = Vec::with_capacity(total);
    for index in 0..total {
        let mut rest = index;
        let mut parameters = BTreeMap::new();
        for (name, values) in axes.iter().rev() {
            parameters.insert((*name).clone(), values[rest % values.len()]);
            rest /= values.len();
        }
        out.push(Generated {
            name: format!("{}{:0width$}", spec.prefix, index + 1, width = width),
            parameters,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(text: &str) -> SweepSpec {
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn the_grid_has_the_product_of_the_values_in_a_fixed_order() {
        let s = spec(r#"{"prefix":"c","parameters":{"b_mm":[1,2],"a_mm":[10,20,30]}}"#);
        let g = expand(&s, &Config::default()).unwrap();
        assert_eq!(g.len(), 6);
        assert_eq!(g[0].name, "c0001");
        // the parameters go in the order of their names (a_mm first), the last one changing fastest
        assert_eq!(
            (g[0].parameters["a_mm"], g[0].parameters["b_mm"]),
            (10.0, 1.0)
        );
        assert_eq!(
            (g[1].parameters["a_mm"], g[1].parameters["b_mm"]),
            (10.0, 2.0)
        );
        assert_eq!(
            (g[2].parameters["a_mm"], g[2].parameters["b_mm"]),
            (20.0, 1.0)
        );
        assert_eq!(
            (g[5].parameters["a_mm"], g[5].parameters["b_mm"]),
            (30.0, 2.0)
        );
    }

    #[test]
    fn the_same_specification_gives_the_same_alternatives() {
        let s = spec(
            r#"{"prefix":"x","parameters":{"w_mm":{"start":0.1,"stop":0.5,"step":0.1},"n":[1,2]}}"#,
        );
        assert_eq!(
            expand(&s, &Config::default()).unwrap(),
            expand(&s, &Config::default()).unwrap()
        );
    }

    #[test]
    fn a_range_includes_its_stop_without_float_drift() {
        let s = spec(r#"{"prefix":"x","parameters":{"w_mm":{"start":0.1,"stop":0.5,"step":0.1}}}"#);
        let g = expand(&s, &Config::default()).unwrap();
        assert_eq!(g.len(), 5);
        assert!((g[4].parameters["w_mm"] - 0.5).abs() < 1e-12);
    }

    #[test]
    fn bad_specifications_are_refused() {
        let cfg = Config::default();
        for text in [
            r#"{"prefix":"","parameters":{"a":[1]}}"#,
            r#"{"prefix":"x","parameters":{}}"#,
            r#"{"prefix":"x","parameters":{"a":[]}}"#,
            r#"{"prefix":"x","parameters":{"a":{"start":1,"stop":0,"step":1}}}"#,
            r#"{"prefix":"x","parameters":{"a":{"start":0,"stop":1,"step":0}}}"#,
            r#"{"prefix":"x","parameters":{"a":{"start":0,"stop":1,"step":-1}}}"#,
        ] {
            assert!(expand(&spec(text), &cfg).is_err(), "{text}");
        }
        assert!(serde_json::from_str::<SweepSpec>(
            r#"{"prefix":"x","parameters":{"a":[1]},"seed":3}"#
        )
        .is_err());
    }

    #[test]
    fn the_size_of_the_grid_is_limited_before_it_is_built() {
        let small = Config {
            max_candidates: 5,
            ..Config::default()
        };
        let s = spec(r#"{"prefix":"x","parameters":{"a":[1,2,3],"b":[1,2]}}"#);
        assert!(matches!(
            expand(&s, &small),
            Err(DexpError::TooLarge { .. })
        ));
        let huge = spec(r#"{"prefix":"x","parameters":{"a":{"start":0,"stop":1e18,"step":1}}}"#);
        assert!(matches!(
            expand(&huge, &Config::default()),
            Err(DexpError::TooLarge { .. })
        ));
    }

    #[test]
    fn a_parameter_written_twice_and_an_array_are_not_a_specification() {
        for text in [
            r#"{"prefix":"x","parameters":{"a_mm":[1,2,3],"a_mm":[9]}}"#,
            r#"["x",{"a_mm":[1]}]"#,
            r#"{"prefix":"x","parameters":{"a_mm":{"start":0,"stop":1,"step":1,"count":5}}}"#,
        ] {
            assert!(
                matches!(SweepSpec::from_json(text), Err(DexpError::BadJson(_))),
                "{text}"
            );
        }
        assert!(SweepSpec::from_json(r#"{"prefix":"x","parameters":{"a_mm":[1]}}"#).is_ok());
    }

    #[test]
    fn a_range_whose_start_is_its_stop_is_one_value() {
        let s = spec(r#"{"prefix":"x","parameters":{"a_mm":{"start":2.5,"stop":2.5,"step":1}}}"#);
        let g = expand(&s, &Config::default()).unwrap();
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].parameters["a_mm"], 2.5);
    }

    #[test]
    fn exactly_the_most_alternatives_are_made_and_the_names_stay_in_order() {
        let s = spec(
            r#"{"prefix":"p","parameters":{"a":{"start":1,"stop":100,"step":1},"b":{"start":1,"stop":100,"step":1}}}"#,
        );
        let g = expand(&s, &Config::default()).unwrap();
        assert_eq!(g.len(), 10_000);
        assert_eq!(g[0].name, "p00001");
        assert_eq!(g[9_999].name, "p10000");
        assert!(g.windows(2).all(|w| w[0].name < w[1].name));
    }

    #[test]
    fn seeded_grids_have_every_combination_exactly_once() {
        let mut state = 5u64;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            1 + (state >> 33) as usize % 5
        };
        for round in 0..40 {
            let sizes = [next(), next(), next()];
            let parameters = ["a", "b", "c"]
                .iter()
                .zip(sizes)
                .map(|(name, n)| {
                    (
                        (*name).to_string(),
                        Values::List((0..n).map(|v| v as f64).collect()),
                    )
                })
                .collect();
            let spec = SweepSpec {
                prefix: "g".into(),
                parameters,
            };
            let grid = expand(&spec, &Config::default()).unwrap();
            assert_eq!(grid.len(), sizes.iter().product::<usize>(), "round {round}");
            let distinct: std::collections::BTreeSet<String> =
                grid.iter().map(|g| format!("{:?}", g.parameters)).collect();
            assert_eq!(distinct.len(), grid.len(), "round {round}");
        }
    }

    #[test]
    fn a_range_never_goes_above_its_stop_or_below_its_start() {
        let cfg = Config::default();
        // 0.1 * 3 is 0.30000000000000004, which is above the stop of 0.3
        let s = spec(r#"{"prefix":"x","parameters":{"a_mm":{"start":0.0,"stop":0.3,"step":0.1}}}"#);
        let g = expand(&s, &cfg).unwrap();
        assert_eq!(g.len(), 4);
        assert_eq!(g[3].parameters["a_mm"], 0.3);
        // the values are the decimals that were asked for, not the sums of binary fractions
        let s = spec(r#"{"prefix":"x","parameters":{"a_mm":{"start":0,"stop":0.9,"step":0.3}}}"#);
        let values: Vec<f64> = expand(&s, &Config::default())
            .unwrap()
            .iter()
            .map(|g| g.parameters["a_mm"])
            .collect();
        assert_eq!(values, [0.0, 0.3, 0.6, 0.9]);
        let mut state = 11u64;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) as f64 / (1u64 << 31) as f64
        };
        for round in 0..300 {
            let start = next() * 10.0 - 5.0;
            let step = 0.001 + next() * 0.3;
            let stop = start + step * (1 + (next() * 20.0) as usize) as f64;
            let spec = SweepSpec {
                prefix: "r".into(),
                parameters: BTreeMap::from([(
                    "a_mm".to_string(),
                    Values::Range { start, stop, step },
                )]),
            };
            let grid = expand(&spec, &cfg).unwrap();
            let values: Vec<f64> = grid.iter().map(|g| g.parameters["a_mm"]).collect();
            assert!(
                values.iter().all(|v| *v >= start && *v <= stop),
                "round {round}"
            );
            assert_eq!(values[0], start, "round {round}");
            assert!(values.windows(2).all(|w| w[0] <= w[1]), "round {round}");
            assert!(
                *values.last().unwrap() > stop - step * 1.0001,
                "round {round}"
            );
        }
    }

    #[test]
    fn a_specification_saved_with_a_byte_order_mark_is_read() {
        let text = "\u{feff}{\"prefix\":\"x\",\"parameters\":{\"a_mm\":[1]}}";
        assert!(SweepSpec::from_json(text).is_ok());
        assert!(SweepSpec::from_json(&format!("\u{feff}{text}")).is_err());
        assert!(SweepSpec::from_json("\u{feff}").is_err());
    }

    #[test]
    fn values_that_are_not_finite_are_refused_in_a_list_and_in_a_range() {
        let cfg = Config::default();
        let one = |values| SweepSpec {
            prefix: "x".into(),
            parameters: BTreeMap::from([("a_mm".to_string(), values)]),
        };
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(expand(&one(Values::List(vec![1.0, bad])), &cfg).is_err());
            for range in [
                Values::Range {
                    start: bad,
                    stop: 1.0,
                    step: 1.0,
                },
                Values::Range {
                    start: 0.0,
                    stop: bad,
                    step: 1.0,
                },
                Values::Range {
                    start: 0.0,
                    stop: 1.0,
                    step: bad,
                },
            ] {
                assert!(expand(&one(range.clone()), &cfg).is_err(), "{range:?}");
            }
        }
        // the whole span of the numbers is too many alternatives and not an overflow or a crash
        let span = Values::Range {
            start: -1e308,
            stop: 1e308,
            step: 1e-300,
        };
        assert!(matches!(
            expand(&one(span), &cfg),
            Err(DexpError::TooLarge { .. })
        ));
        let tiny = Values::Range {
            start: 0.0,
            stop: 1.0,
            step: 1e-320,
        };
        assert!(matches!(
            expand(&one(tiny), &cfg),
            Err(DexpError::TooLarge { .. })
        ));
    }

    #[test]
    fn a_list_with_a_repeated_value_is_refused_with_a_stable_code() {
        let cfg = Config::default();
        let s = spec(r#"{"prefix":"x","parameters":{"a_mm":[1,1,2]}}"#);
        let error = expand(&s, &cfg).unwrap_err();
        assert!(matches!(
            error,
            DexpError::RepeatedValue { ref parameter, value } if parameter == "a_mm" && value == 1.0
        ));
        assert_eq!(error.code(), Some("PHOENIX-DEXP-101"));
        let text = error.to_string();
        assert!(text.starts_with("PHOENIX-DEXP-101: "), "{text}");
        assert!(
            text.contains("`a_mm`") && text.contains("more than once"),
            "{text}"
        );
    }

    #[test]
    fn a_repeated_value_is_found_wherever_it_is_and_zero_equals_minus_zero() {
        let cfg = Config::default();
        for text in [
            r#"{"prefix":"x","parameters":{"a_mm":[1,2,1]}}"#,
            r#"{"prefix":"x","parameters":{"a_mm":[0.5,0.5]}}"#,
            r#"{"prefix":"x","parameters":{"a_mm":[0,-0.0]}}"#,
            r#"{"prefix":"x","parameters":{"b":[1,2],"a_mm":[3,4,3]}}"#,
        ] {
            assert!(
                matches!(
                    expand(&spec(text), &cfg),
                    Err(DexpError::RepeatedValue { .. })
                ),
                "{text}"
            );
        }
        // other errors do not carry the code
        assert_eq!(DexpError::BadInput("x".into()).code(), None);
    }

    #[test]
    fn a_list_of_different_values_is_still_expanded_and_the_range_is_unchanged() {
        let cfg = Config::default();
        let s = spec(r#"{"prefix":"x","parameters":{"a_mm":[1,2,3],"b":[-1,0,1]}}"#);
        assert_eq!(expand(&s, &cfg).unwrap().len(), 9);
        // the same value in two different parameters is not a repeat
        let t = spec(r#"{"prefix":"x","parameters":{"a_mm":[1,2],"b_mm":[1,2]}}"#);
        assert_eq!(expand(&t, &cfg).unwrap().len(), 4);
    }

    #[test]
    fn the_names_get_wider_with_the_size_of_the_grid_and_stay_in_order() {
        let cfg = Config {
            max_candidates: 20_000,
            ..Config::default()
        };
        let s = spec(r#"{"prefix":"n","parameters":{"a":{"start":1,"stop":12345,"step":1}}}"#);
        let g = expand(&s, &cfg).unwrap();
        assert_eq!(g.len(), 12_345);
        assert_eq!(g[0].name, "n00001");
        assert_eq!(g[12_344].name, "n12345");
        assert!(g.windows(2).all(|w| w[0].name < w[1].name));
        let small = spec(r#"{"prefix":"n","parameters":{"a":[1,2,3]}}"#);
        assert_eq!(expand(&small, &cfg).unwrap()[2].name, "n0003");
    }
}
