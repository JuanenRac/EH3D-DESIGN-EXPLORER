// =============================================================================
// EH3D-DESIGN-EXPLORER - src/assemble.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! A study put together from its pieces: the figures that tools wrote for the alternatives are merged into a study, and a study is checked against the sweep
//! it says it was made from, so that every alternative can be rebuilt from its parameters.
//!
//! A figures file is `{"source": "tool version", "figures": {"alternative": {"criterion": value}}}`. Nothing is guessed: a figure for an unknown alternative
//! or criterion, a file without a source and two different figures for the same place are refused.

use crate::config::Config;
use crate::error::DexpError;
use crate::explore::{unique_map, Finding, Metric, Study};
use crate::sweep::{expand, SweepSpec};
use crate::Code;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The figures of one run of a tool.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Figures {
    /// The tool and its version.
    pub source: String,
    /// The figures by alternative and criterion.
    #[serde(deserialize_with = "nested_map")]
    pub figures: BTreeMap<String, BTreeMap<String, f64>>,
}

#[derive(Deserialize)]
struct Row(#[serde(deserialize_with = "unique_map")] BTreeMap<String, f64>);

fn nested_map<'de, D>(deserializer: D) -> Result<BTreeMap<String, BTreeMap<String, f64>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let rows: BTreeMap<String, Row> = unique_map(deserializer)?;
    Ok(rows.into_iter().map(|(k, v)| (k, v.0)).collect())
}

impl Figures {
    /// Read a figures file from JSON.
    pub fn from_json(text: &str) -> Result<Figures, DexpError> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if !text.trim_start().starts_with('{') {
            return Err(DexpError::BadJson("a JSON object was expected".into()));
        }
        let figures: Figures =
            serde_json::from_str(text).map_err(|e| DexpError::BadJson(e.to_string()))?;
        if figures.source.trim().is_empty() {
            return Err(DexpError::BadInput(
                "a figures file must name the tool and version in `source`".into(),
            ));
        }
        Ok(figures)
    }
}

/// What is read of a report of EH3D-DESIGN-VERIFIER (`report --json`); the rest of it is not needed here.
#[derive(Deserialize)]
struct Report {
    findings: Vec<ReportFinding>,
    problems: Vec<ReportProblem>,
    hash: String,
}

#[derive(Deserialize)]
struct ReportFinding {
    severity: String,
    state: String,
}

#[derive(Deserialize)]
struct ReportProblem {
    code: String,
}

/// The code of the verifier for a required area that was not run.
const AREA_NOT_RUN: &str = "PHOENIX-DVER-005";

/// The figures of one alternative from the verifier's report of it: the confirmed errors, the confirmed warnings and the findings (other than information)
/// that could not be decided. A report that says a required area was not run is refused: a count of nothing found there would look like a good figure.
pub fn figures_of_report(alternative: &str, text: &str) -> Result<Figures, DexpError> {
    let bad = |message: &str| DexpError::BadInput(message.into());
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if !text.trim_start().starts_with('{') {
        return Err(DexpError::BadJson("a JSON object was expected".into()));
    }
    let report: Report =
        serde_json::from_str(text).map_err(|e| DexpError::BadJson(e.to_string()))?;
    if alternative.trim().is_empty() {
        return Err(bad("the alternative needs a name"));
    }
    if report.hash.len() != 64 || !report.hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(bad("the report has no hash of 64 hexadecimal digits"));
    }
    if report.problems.iter().any(|p| p.code == AREA_NOT_RUN) {
        return Err(bad("the report says that a required area was not run"));
    }
    let count = |state: &str, severity: &str| {
        report
            .findings
            .iter()
            .filter(|f| f.state == state && f.severity == severity)
            .count() as f64
    };
    let row = BTreeMap::from([
        ("errors".to_string(), count("confirmed", "error")),
        ("warnings".to_string(), count("confirmed", "warning")),
        (
            "undecided".to_string(),
            count("inconclusive", "error") + count("inconclusive", "warning"),
        ),
    ]);
    Ok(Figures {
        source: format!("eh3d-design-verifier report {}", &report.hash[..16]),
        figures: BTreeMap::from([(alternative.to_string(), row)]),
    })
}

/// Merge the figures of the files into the study. The study is changed only when every figure can be merged.
pub fn collect(study: &mut Study, files: &[Figures]) -> Result<usize, DexpError> {
    let mut merged = study.clone();
    let mut places: BTreeMap<String, usize> = BTreeMap::new();
    for (index, candidate) in merged.candidates.iter().enumerate() {
        if places.insert(candidate.name.clone(), index).is_some() {
            return Err(DexpError::BadInput(format!(
                "the study names two alternatives `{}`, so a figure cannot be placed",
                candidate.name
            )));
        }
    }
    let mut added = 0;
    for file in files {
        for (name, row) in &file.figures {
            let index = *places.get(name).ok_or_else(|| {
                DexpError::BadInput(format!("there is no alternative named `{name}`"))
            })?;
            for (criterion, value) in row {
                if !merged.criteria.contains_key(criterion) {
                    return Err(DexpError::BadInput(format!(
                        "`{criterion}` is not a criterion of the study"
                    )));
                }
                let metric = Metric {
                    value: *value,
                    source: file.source.clone(),
                };
                match merged.candidates[index].metrics.get(criterion) {
                    Some(old) if *old == metric => {}
                    Some(_) => {
                        return Err(DexpError::BadInput(format!(
                            "`{name}` already has another figure for `{criterion}`"
                        )))
                    }
                    None => {
                        merged.candidates[index]
                            .metrics
                            .insert(criterion.clone(), metric);
                        added += 1;
                    }
                }
            }
        }
    }
    *study = merged;
    Ok(added)
}

/// Check that the alternatives of a study are the ones the sweep gives: none missing, none more, and the same parameters.
pub fn rebuild_check(
    spec: &SweepSpec,
    study: &Study,
    config: &Config,
) -> Result<Vec<Finding>, DexpError> {
    let grid = expand(spec, config)?;
    let mut expected: BTreeMap<&str, &BTreeMap<String, f64>> = grid
        .iter()
        .map(|g| (g.name.as_str(), &g.parameters))
        .collect();
    let mut out = Vec::new();
    let mut finding = |code, subject: &str, message: String| {
        out.push(Finding {
            code,
            subject: subject.to_string(),
            message,
        });
    };
    for candidate in &study.candidates {
        match expected.remove(candidate.name.as_str()) {
            None => finding(
                Code::NotInSweep,
                &candidate.name,
                "the sweep does not give this alternative, or gives it once and the study twice"
                    .into(),
            ),
            Some(parameters) if *parameters != candidate.parameters => {
                let differ: Vec<&str> = parameters
                    .keys()
                    .chain(candidate.parameters.keys())
                    .filter(|k| parameters.get(*k) != candidate.parameters.get(*k))
                    .map(String::as_str)
                    .collect::<std::collections::BTreeSet<_>>()
                    .into_iter()
                    .collect();
                finding(
                    Code::ParameterDiffers,
                    &candidate.name,
                    format!(
                        "the parameters are not the ones of the sweep: {}",
                        differ.join(", ")
                    ),
                );
            }
            Some(_) => {}
        }
    }
    for name in expected.keys() {
        finding(
            Code::MissingFromStudy,
            name,
            "the sweep gives this alternative and the study does not have it".into(),
        );
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn study() -> Study {
        Study::from_json(
            r#"{"criteria":{"cost_eur":"min","temp_c":"min"},"candidates":[
                {"name":"c0001","parameters":{"w_mm":1}},{"name":"c0002","parameters":{"w_mm":2}}]}"#,
            &Config::default(),
        )
        .unwrap()
    }

    fn figures(source: &str, body: &str) -> Figures {
        Figures::from_json(&format!(r#"{{"source":"{source}","figures":{body}}}"#)).unwrap()
    }

    #[test]
    fn figures_of_several_tools_are_merged_with_their_sources() {
        let mut s = study();
        let cost = figures(
            "cost 1.0",
            r#"{"c0001":{"cost_eur":3},"c0002":{"cost_eur":4}}"#,
        );
        let temp = figures("thermal 2.0", r#"{"c0001":{"temp_c":50}}"#);
        assert_eq!(collect(&mut s, &[cost.clone(), temp]).unwrap(), 3);
        assert_eq!(s.candidates[0].metrics["temp_c"].source, "thermal 2.0");
        assert_eq!(s.candidates[1].metrics["cost_eur"].value, 4.0);
        // the same figure again changes nothing
        assert_eq!(collect(&mut s, &[cost]).unwrap(), 0);
    }

    #[test]
    fn a_figure_that_cannot_be_placed_is_refused_and_the_study_is_left_as_it_was() {
        for body in [
            r#"{"nobody":{"cost_eur":1}}"#,
            r#"{"c0001":{"cost_eru":1}}"#,
        ] {
            let mut s = study();
            let good = figures("a 1", r#"{"c0001":{"temp_c":1}}"#);
            assert!(collect(&mut s, &[good, figures("b 1", body)]).is_err());
            assert_eq!(s, study(), "{body}");
        }
        let mut s = study();
        let one = figures("a 1", r#"{"c0001":{"temp_c":1}}"#);
        let other = figures("a 1", r#"{"c0001":{"temp_c":2}}"#);
        assert!(collect(&mut s, &[one, other]).is_err());
        assert!(Figures::from_json(r#"{"source":" ","figures":{}}"#).is_err());
        assert!(Figures::from_json(r#"{"source":"a","figures":{"x":{},"x":{}}}"#).is_err());
        assert!(Figures::from_json("[]").is_err());
    }

    #[test]
    fn a_study_is_checked_against_the_sweep_it_was_made_from() {
        let spec = SweepSpec::from_json(r#"{"prefix":"c","parameters":{"w_mm":[1,2]}}"#).unwrap();
        let config = Config::default();
        assert!(rebuild_check(&spec, &study(), &config).unwrap().is_empty());
        let mut changed = study();
        changed.candidates[0].parameters.insert("w_mm".into(), 1.5);
        changed.candidates[1].name = "typed-by-hand".into();
        let codes: Vec<&str> = rebuild_check(&spec, &changed, &config)
            .unwrap()
            .iter()
            .map(|f| f.code.as_str())
            .collect();
        assert_eq!(
            codes,
            ["PHOENIX-DEXP-009", "PHOENIX-DEXP-007", "PHOENIX-DEXP-008"]
        );
    }
}
