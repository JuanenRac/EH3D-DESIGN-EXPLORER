// =============================================================================
// EH3D-DESIGN-EXPLORER - src/cli.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The command line. It is a thin layer: parsing the arguments and printing; the work lives in the other modules.
//!
//! Exit codes: 0 done and nothing found, 1 the study has findings (`check`, and also `front` and `compare`, which run the check first), 2 the input or the arguments are unusable.

use crate::assemble::{self, Figures};
use crate::branches::{BranchComparison, Branches};
use crate::config::Config;
use crate::error::DexpError;
use crate::explore::Study;
use crate::history;
use crate::report;
use crate::sweep::{expand, SweepSpec};
use eh3d_cli_kit::out::CheckedOut;
use eh3d_cli_kit::text::one_line;
use eh3d_i18n::Lang;
use std::io::Write;
use std::path::Path;

const USAGE: &str = "\
eh3d-design-explorer [--config FILE] <command>

  check <study.json>                      list what makes a comparison less reliable: repeated names, missing figures, figures without a source
  front <study.json>                      the place of every alternative: non-dominated, or dominated and by whom (no single best is named)
  compare <study.json> <first> <second>   the parameters and figures that differ between two alternatives, and which side is better on each
  branches <branches.json> <first> <second>
                                          compare two branches of the history of a design by what each did to each object: only one touched it,
                                          both agree, or both changed it in different ways (a conflict, exit 1); nothing is merged
  sweep <spec.json>                       the grid of alternatives of a parametric sweep, in a fixed order
  report [--lang CODE] <study.json>       the comparison as a document: criteria, every alternative with its figures and place, the tools they come from and
                                          the findings (--lang: en, es, de, fr, it, ja, zh or pt; English when it is not given)
  figures <alternative> <report.json>     the figures of one alternative (errors, warnings, undecided) from the verifier's report of it (report --json),
                                          as a file that `collect` reads
  collect <study.json> <figures.json>...  merge the figures that tools wrote into the study and print it; an unknown alternative or criterion, a missing
                                          source or two different figures for one place are refused
  verify <spec.json> <study.json>         check that the alternatives of the study are the ones the sweep gives (exit 1 when they are not)
  history <first.json> <second.json>      compare two history files of the design as two branches, after checking their chains of hashes (exit 1 on a conflict)

`front` and `compare` run the check first: the findings go to the error output and the exit code is 1, but the answer is still printed.
Exit codes: 0 done, 1 findings, 2 unusable input.
";

/// Reads an input file by the rule of the suite (`eh3d-cli-kit`): only a regular file, never more than the limit, UTF-8.
fn read_text(path: &Path, limit: u64) -> Result<String, DexpError> {
    eh3d_cli_kit::text::read_text(path, limit).map_err(|error| {
        let io = |kind, message: &str| DexpError::Io {
            path: path.to_path_buf(),
            source: std::io::Error::new(kind, message.to_string()),
        };
        match error.code {
            eh3d_safepath::SafeCode::TooLarge => DexpError::TooLarge { what: "input file" },
            eh3d_safepath::SafeCode::NotRegularFile => {
                io(std::io::ErrorKind::InvalidInput, "it is not a regular file")
            }
            eh3d_safepath::SafeCode::NotUtf8 => io(
                std::io::ErrorKind::InvalidData,
                "stream did not contain valid UTF-8",
            ),
            _ => DexpError::Io {
                path: path.to_path_buf(),
                source: std::io::Error::other(error.detail),
            },
        }
    })
}

/// Run the command line with the given arguments (without the program name). Returns the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut checked = CheckedOut::new(out);
    let code = run_unchecked(args, &mut checked, err);
    match checked.finish() {
        Ok(()) => code,
        Err(error) => {
            let _ = writeln!(err, "error: the result could not be written: {error}");
            2
        }
    }
}

/// The command line itself; what it prints goes through [`CheckedOut`].
fn run_unchecked(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        let _ = out.write_all(USAGE.as_bytes());
        return 0;
    }
    match dispatch(args, out, err) {
        Ok(code) => code,
        Err(None) => {
            let _ = err.write_all(USAGE.as_bytes());
            2
        }
        Err(Some(error)) => {
            let _ = writeln!(err, "error: {}", one_line(&error.to_string()));
            2
        }
    }
}

/// The findings of the check, one line each, on the error output; the exit code to use (1 with findings, 0 without).
fn report_findings(study: &Study, err: &mut dyn Write) -> i32 {
    let findings = study.check();
    for f in &findings {
        let subject = if f.subject.is_empty() {
            String::new()
        } else {
            format!(" [{}]", f.subject)
        };
        let line = format!("{}{}: {}", f.code.as_str(), subject, f.message);
        let _ = writeln!(err, "{}", one_line(&line));
    }
    if findings.is_empty() {
        0
    } else {
        let _ = writeln!(err, "# {} findings", findings.len());
        1
    }
}

fn dispatch(
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, Option<DexpError>> {
    let mut args = args.to_vec();
    let mut config = Config::default();
    if args.first().map(String::as_str) == Some("--config") {
        if args.len() < 3 {
            return Err(None);
        }
        config = Config::parse(&read_text(Path::new(&args[1]), 1024 * 1024).map_err(Some)?)
            .map_err(Some)?;
        args.drain(..2);
    }
    let rest: Vec<&str> = args.iter().map(String::as_str).collect();
    let text = |path: &str| read_text(Path::new(path), config.max_file_bytes).map_err(Some);
    match rest.as_slice() {
        ["check", path] => {
            let study = Study::from_json(&text(path)?, &config).map_err(Some)?;
            let findings = study.check();
            for f in &findings {
                let subject = if f.subject.is_empty() {
                    String::new()
                } else {
                    format!(" [{}]", f.subject)
                };
                let line = format!("{}{}: {}", f.code.as_str(), subject, f.message);
                let _ = writeln!(out, "{}", one_line(&line));
            }
            let _ = writeln!(out, "# {} findings", findings.len());
            Ok(if findings.is_empty() { 0 } else { 1 })
        }
        ["front", path] => {
            let study = Study::from_json(&text(path)?, &config).map_err(Some)?;
            let _ = writeln!(out, "{}", pretty(&study.placements(&config)));
            Ok(report_findings(&study, err))
        }
        ["compare", path, first, second] => {
            let study = Study::from_json(&text(path)?, &config).map_err(Some)?;
            let mut changes = study.difference(first, second).map_err(Some)?;
            // A figure that `front` treats as equal must not be called better here.
            for change in &mut changes {
                if let ("metric", Some(x), Some(y)) = (change.kind, change.from, change.to) {
                    if (x - y).abs() <= config.equal_within * x.abs().max(y.abs()) {
                        change.better = "equal";
                    }
                }
            }
            let _ = writeln!(out, "{}", pretty(&changes));
            if changes.is_empty() {
                let _ = writeln!(
                    out,
                    "# equal: the two alternatives have the same parameters and figures"
                );
            }
            Ok(report_findings(&study, err))
        }
        ["branches", path, first, second] => {
            let set = Branches::from_json(&text(path)?, &config).map_err(Some)?;
            let comparison = set.compare(first, second).map_err(Some)?;
            Ok(print_comparison(&comparison, out, err))
        }
        ["history", first, second] => {
            let (a, b) = (text(first)?, text(second)?);
            let comparison = history::compare((first, &a), (second, &b), &config).map_err(Some)?;
            Ok(print_comparison(&comparison, out, err))
        }
        ["report", path] => {
            let study = Study::from_json(&text(path)?, &config).map_err(Some)?;
            let _ = write!(out, "{}", report::render(&study, &config, Lang::En));
            Ok(if study.check().is_empty() { 0 } else { 1 })
        }
        ["report", "--lang", code, path] => {
            let lang = Lang::ALL
                .into_iter()
                .find(|l| l.code() == *code)
                .ok_or_else(|| {
                    Some(DexpError::BadInput(format!(
                        "`{code}` is not a language of the suite: en, es, de, fr, it, ja, zh or pt"
                    )))
                })?;
            let study = Study::from_json(&text(path)?, &config).map_err(Some)?;
            let _ = write!(out, "{}", report::render(&study, &config, lang));
            Ok(if study.check().is_empty() { 0 } else { 1 })
        }
        ["figures", alternative, report] => {
            let figures = assemble::figures_of_report(alternative, &text(report)?).map_err(Some)?;
            let _ = writeln!(out, "{}", pretty(&figures));
            Ok(0)
        }
        ["collect", path, first, others @ ..] => {
            let mut study = Study::from_json(&text(path)?, &config).map_err(Some)?;
            let mut files = Vec::new();
            for file in std::iter::once(first).chain(others) {
                files.push(Figures::from_json(&text(file)?).map_err(Some)?);
            }
            let added = assemble::collect(&mut study, &files).map_err(Some)?;
            let _ = writeln!(out, "{}", pretty(&study));
            let _ = writeln!(err, "# {added} figures added");
            Ok(0)
        }
        ["verify", spec, path] => {
            let spec = SweepSpec::from_json(&text(spec)?).map_err(Some)?;
            let study = Study::from_json(&text(path)?, &config).map_err(Some)?;
            let findings = assemble::rebuild_check(&spec, &study, &config).map_err(Some)?;
            for f in &findings {
                let line = format!("{} [{}]: {}", f.code.as_str(), f.subject, f.message);
                let _ = writeln!(out, "{}", one_line(&line));
            }
            let _ = writeln!(out, "# {} findings", findings.len());
            Ok(i32::from(!findings.is_empty()))
        }
        ["sweep", path] => {
            let spec = SweepSpec::from_json(&text(path)?).map_err(Some)?;
            let grid = expand(&spec, &config).map_err(Some)?;
            let _ = writeln!(out, "{}", pretty(&grid));
            Ok(0)
        }
        _ => Err(None),
    }
}

/// The comparison of two branches as JSON; exit code 1 and a line on the error output when there is a conflict.
fn print_comparison(
    comparison: &BranchComparison,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let _ = writeln!(out, "{}", pretty(comparison));
    // two histories of one design start with the same operation: without one they are most likely the wrong files
    if comparison.common == 0 && comparison.only_first > 0 && comparison.only_second > 0 {
        let _ = writeln!(
            err,
            "# warning: the two branches share no operation: check that they come from the same design"
        );
    }
    if comparison.conflicts > 0 {
        let _ = writeln!(
            err,
            "# {} objects in conflict: both branches changed them in different ways",
            comparison.conflicts
        );
        return 1;
    }
    0
}

fn pretty<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn two_branches_without_a_common_operation_are_told() {
        let comparison = |common| BranchComparison {
            first: "a".into(),
            second: "b".into(),
            common,
            only_first: 1,
            only_second: 1,
            objects: Vec::new(),
            conflicts: 0,
        };
        for (common, told) in [(0, true), (1, false)] {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            assert_eq!(print_comparison(&comparison(common), &mut out, &mut err), 0);
            let err = String::from_utf8(err).unwrap();
            assert_eq!(err.contains("share no operation"), told, "{err}");
        }
    }

    fn run_args(args: &[&str]) -> (i32, String, String) {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&args, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    fn file(dir: &tempfile::TempDir, name: &str, text: &str) -> String {
        let p = dir.path().join(name);
        fs::write(&p, text).unwrap();
        p.to_string_lossy().into_owned()
    }

    const STUDY: &str = r#"{"criteria":{"cost_eur":"min","temp_c":"min"},"candidates":[
      {"name":"cheap","parameters":{"w_mm":0.2},"metrics":{"cost_eur":{"value":1,"source":"t 1"},"temp_c":{"value":90,"source":"t 1"}}},
      {"name":"cool","parameters":{"w_mm":0.6},"metrics":{"cost_eur":{"value":3,"source":"t 1"},"temp_c":{"value":50,"source":"t 1"}}},
      {"name":"bad","parameters":{"w_mm":0.3},"metrics":{"cost_eur":{"value":4,"source":"t 1"},"temp_c":{"value":95,"source":"t 1"}}}]}"#;

    #[test]
    fn front_shows_every_alternative_and_names_no_winner() {
        let dir = tempfile::tempdir().unwrap();
        let s = file(&dir, "s.json", STUDY);
        let (code, out, _) = run_args(&["front", &s]);
        assert_eq!(code, 0);
        assert!(
            out.contains("\"name\": \"bad\"") && out.contains("\"dominated_by\""),
            "{out}"
        );
        assert_eq!(out.matches("\"non_dominated\": true").count(), 2, "{out}");
    }

    #[test]
    fn check_compare_and_sweep_work_on_files() {
        let dir = tempfile::tempdir().unwrap();
        let s = file(&dir, "s.json", STUDY);
        let (code, out, _) = run_args(&["check", &s]);
        assert_eq!(code, 0, "{out}");
        let (code, out, _) = run_args(&["compare", &s, "cheap", "cool"]);
        assert_eq!(code, 0);
        assert!(
            out.contains("\"better\": \"first\"") && out.contains("\"better\": \"second\""),
            "{out}"
        );
        let spec = file(
            &dir,
            "w.json",
            r#"{"prefix":"c","parameters":{"a_mm":[1,2]}}"#,
        );
        let (code, out, _) = run_args(&["sweep", &spec]);
        assert_eq!(code, 0);
        assert!(
            out.contains("\"c0001\"") && out.contains("\"c0002\""),
            "{out}"
        );
    }

    #[test]
    fn findings_exit_1_and_bad_input_exits_2() {
        let dir = tempfile::tempdir().unwrap();
        let dup = file(&dir, "d.json", &STUDY.replace("\"cool\"", "\"cheap\""));
        let (code, out, _) = run_args(&["check", &dup]);
        assert_eq!(code, 1);
        assert!(out.contains("PHOENIX-DEXP-001"), "{out}");
        let junk = file(&dir, "j.json", "{");
        assert_eq!(run_args(&["front", &junk]).0, 2);
        let s = file(&dir, "s.json", STUDY);
        assert_eq!(run_args(&["compare", &s, "cheap", "nobody"]).0, 2);
        assert_eq!(run_args(&["front", "missing.json"]).0, 2);
        assert_eq!(run_args(&[]).0, 2);
    }

    fn branches_file(dir: &tempfile::TempDir, second_after: &str) -> String {
        let h = |n: u64| format!("{n:064x}");
        let text = format!(
            r#"{{"branches":{{
              "main":[{{"hash":"{}","kind":"moved","object":"R1","after":"1"}},{{"hash":"{}","kind":"set","object":"R2","after":"4"}}],
              "alt":[{{"hash":"{}","kind":"moved","object":"R1","after":"1"}},{{"hash":"{}","kind":"set","object":"R2","after":"{second_after}"}}]}}}}"#,
            h(1),
            h(2),
            h(1),
            h(3)
        );
        file(dir, "b.json", &text)
    }

    #[test]
    fn branches_without_a_conflict_exit_0_and_with_one_exit_1() {
        let dir = tempfile::tempdir().unwrap();
        let same = branches_file(&dir, "4");
        let (code, out, err) = run_args(&["branches", &same, "main", "alt"]);
        assert_eq!(code, 0, "{out}{err}");
        assert!(out.contains("\"class\": \"agree\""), "{out}");
        assert!(out.contains("\"common\": 1"), "{out}");
        let clash = branches_file(&dir, "5");
        let (code, out, err) = run_args(&["branches", &clash, "main", "alt"]);
        assert_eq!(code, 1, "{out}{err}");
        assert!(out.contains("\"class\": \"conflict\""), "{out}");
        assert!(err.contains("1 objects in conflict"), "{err}");
    }

    #[test]
    fn branches_with_bad_input_exit_2() {
        let dir = tempfile::tempdir().unwrap();
        let ok = branches_file(&dir, "4");
        assert_eq!(run_args(&["branches", &ok, "main", "nobody"]).0, 2);
        assert_eq!(run_args(&["branches", &ok, "main"]).0, 2);
        assert_eq!(run_args(&["branches", "missing.json", "a", "b"]).0, 2);
        let junk = file(
            &dir,
            "j.json",
            r#"{"branches":{"a":[{"hash":"x","kind":"k","object":"o"}]}}"#,
        );
        assert_eq!(run_args(&["branches", &junk, "a", "a"]).0, 2);
    }

    #[test]
    fn front_and_compare_run_the_check_and_exit_1_with_findings_but_still_answer() {
        let dir = tempfile::tempdir().unwrap();
        let dup = file(&dir, "d.json", &STUDY.replace("\"bad\"", "\"cheap\""));
        let (code, out, err) = run_args(&["front", &dup]);
        assert_eq!(code, 1);
        assert!(out.contains("\"name\""), "{out}");
        assert!(err.contains("PHOENIX-DEXP-001"), "{err}");
        let s = file(&dir, "s.json", STUDY);
        let (code, out, _) = run_args(&["compare", &s, "cheap", "cheap"]);
        assert_eq!(code, 0);
        assert!(out.contains("# equal"), "{out}");
    }

    #[test]
    fn report_collect_verify_and_history_work_on_files() {
        let dir = tempfile::tempdir().unwrap();
        let spec = file(
            &dir,
            "w.json",
            r#"{"prefix":"c","parameters":{"a_mm":[1,2]}}"#,
        );
        let study = file(
            &dir,
            "s.json",
            r#"{"criteria":{"cost_eur":"min"},"candidates":[{"name":"c0001","parameters":{"a_mm":1}},{"name":"c0002","parameters":{"a_mm":2}}]}"#,
        );
        let figures = file(
            &dir,
            "f.json",
            r#"{"source":"cost 1","figures":{"c0001":{"cost_eur":5},"c0002":{"cost_eur":4}}}"#,
        );
        let (code, out, err) = run_args(&["collect", &study, &figures]);
        assert_eq!(code, 0, "{err}");
        assert!(err.contains("# 2 figures added"), "{err}");
        let full = file(&dir, "full.json", &out);
        let (code, out, _) = run_args(&["report", "--lang", "es", &full]);
        assert_eq!(code, 0);
        assert!(out.starts_with("# Comparación de alternativas\n"), "{out}");
        assert!(out.contains("| c0001 | 5 | dominada por c0002 |"), "{out}");
        assert_eq!(run_args(&["report", &full]).0, 0);
        assert_eq!(run_args(&["report", &study]).0, 1);
        let (code, _, err) = run_args(&["report", "--lang", "xx", &full]);
        assert_eq!(code, 2);
        assert!(err.contains("not a language"), "{err}");
        let (code, out, _) = run_args(&["verify", &spec, &full]);
        assert_eq!(code, 0, "{out}");
        let other = file(
            &dir,
            "x.json",
            r#"{"prefix":"c","parameters":{"a_mm":[1,3]}}"#,
        );
        let (code, out, _) = run_args(&["verify", &other, &full]);
        assert_eq!(code, 1);
        assert!(out.contains("PHOENIX-DEXP-009 [c0002]"), "{out}");
        let a = file(&dir, "a.json", &crate::history::tests::history("C1", "5"));
        let b = file(&dir, "b.json", &crate::history::tests::history("C1", "6"));
        let (code, out, err) = run_args(&["history", &a, &b]);
        assert_eq!(code, 1, "{out}{err}");
        assert!(out.contains("\"class\": \"conflict\""), "{out}");
        assert_eq!(run_args(&["history", &a, &a]).0, 2);
        assert_eq!(run_args(&["history", &a, &study]).0, 2);
        assert_eq!(run_args(&["collect", &study]).0, 2);
        assert_eq!(run_args(&["verify", &spec]).0, 2);
    }

    #[test]
    fn the_settings_limit_the_sweep() {
        let dir = tempfile::tempdir().unwrap();
        let spec = file(
            &dir,
            "w.json",
            r#"{"prefix":"c","parameters":{"a":[1,2,3]}}"#,
        );
        let cfg = file(&dir, "c.cfg", "max_candidates = 2\n");
        let (code, _, err) = run_args(&["--config", &cfg, "sweep", &spec]);
        assert_eq!(code, 2);
        assert!(err.contains("limit exceeded"), "{err}");
    }

    #[test]
    fn compare_calls_no_side_better_when_the_front_treats_the_figures_as_equal() {
        let work = tempfile::tempdir().unwrap();
        let study = work.path().join("s.json");
        let settings = work.path().join("c.cfg");
        std::fs::write(
            &study,
            r#"{"criteria":{"mass_g":"min"},"candidates":[
                {"name":"a","metrics":{"mass_g":{"value":100.0,"source":"t 1"}}},
                {"name":"b","metrics":{"mass_g":{"value":100.5,"source":"t 1"}}}]}"#,
        )
        .unwrap();
        std::fs::write(&settings, "equal_within = 0.01\n").unwrap();
        let run = |args: &[&str]| {
            let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = crate::cli::run(&args, &mut out, &mut err);
            (code, String::from_utf8(out).unwrap())
        };
        let path = study.to_str().unwrap();
        let (code, text) = run(&[
            "--config",
            settings.to_str().unwrap(),
            "compare",
            path,
            "a",
            "b",
        ]);
        assert_eq!(code, 0, "{text}");
        assert!(text.contains(r#""better": "equal""#), "{text}");
        let (code, text) = run(&["compare", path, "a", "b"]);
        assert_eq!(code, 0, "{text}");
        assert!(text.contains(r#""better": "first""#), "{text}");
    }

    #[test]
    fn names_read_from_the_input_cannot_start_a_line_of_their_own() {
        let work = tempfile::tempdir().unwrap();
        let file = |name: &str, text: &str| {
            let path = work.path().join(name);
            std::fs::write(&path, text).unwrap();
            path.to_string_lossy().into_owned()
        };
        let call = |list: &[&str]| {
            let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = run(&args, &mut out, &mut err);
            let out = String::from_utf8(out).unwrap();
            let err = String::from_utf8(err).unwrap();
            for c in out.chars().chain(err.chars()) {
                assert!(
                    c == '\n' || !(c.is_control() || c == '\u{2028}' || c == '\u{2029}'),
                    "{c:?} in {out}{err}"
                );
            }
            (code, out, err)
        };
        let twice = file(
            "twice.json",
            r#"{"criteria":{"cost_eur":"min"},"candidates":[{"name":"a\nforged"},{"name":"a\nforged"}]}"#,
        );
        let (code, out, _) = call(&["check", &twice]);
        assert_eq!(code, 1, "{out}");
        assert!(out.contains("forged"), "{out}");
        for line in out.lines() {
            assert!(
                line.starts_with("PHOENIX-") || line.starts_with("# "),
                "{out}"
            );
        }
        let (code, _, err) = call(&["front", &twice]);
        assert_eq!(code, 1, "{err}");
        assert!(err.contains("forged"), "{err}");
        for line in err.lines() {
            assert!(
                line.starts_with("PHOENIX-") || line.starts_with("# "),
                "{err}"
            );
        }
        let unknown = file("unknown.json", r#"{"x\nforged\u2028":1}"#);
        let (code, _, err) = call(&["check", &unknown]);
        assert_eq!(code, 2, "{err}");
        assert_eq!(err.lines().count(), 1, "{err}");
        assert!(err.contains("forged"), "{err}");
    }

    #[test]
    fn a_study_a_specification_and_a_settings_file_saved_with_a_byte_order_mark_are_read() {
        let dir = tempfile::tempdir().unwrap();
        let s = file(&dir, "s.json", &format!("\u{feff}{STUDY}"));
        let spec = file(
            &dir,
            "p.json",
            "\u{feff}{\"prefix\":\"x\",\"parameters\":{\"a_mm\":[1,2]}}",
        );
        let cfg = file(&dir, "c.cfg", "\u{feff}equal_within = 0.01\n");
        assert_eq!(run_args(&["check", &s]).0, 0);
        assert_eq!(run_args(&["--config", &cfg, "front", &s]).0, 0);
        assert_eq!(run_args(&["sweep", &spec]).0, 0);
        assert_eq!(run_args(&["compare", &s, "cheap", "cool"]).0, 0);
    }

    #[test]
    fn a_directory_and_a_file_that_is_not_text_exit_2_with_one_line() {
        let dir = tempfile::tempdir().unwrap();
        let binary = dir.path().join("binary.json");
        fs::write(&binary, [0xff_u8, 0xfe, 0x00, 0x7b]).unwrap();
        let folder = dir.path().to_str().unwrap();
        let binary = binary.to_str().unwrap();
        for list in [
            vec!["check", folder],
            vec!["front", binary],
            vec!["compare", binary, "a", "b"],
            vec!["sweep", folder],
            vec!["--config", binary, "check", binary],
        ] {
            let (code, out, err) = run_args(&list);
            assert_eq!(code, 2, "{list:?} {out}");
            assert!(err.starts_with("error: "), "{err}");
            assert_eq!(err.lines().count(), 1, "{err}");
        }
    }

    #[test]
    fn a_sweep_prints_every_alternative_once_and_a_range_ends_on_its_stop() {
        let dir = tempfile::tempdir().unwrap();
        let spec = file(
            &dir,
            "p.json",
            r#"{"prefix":"x","parameters":{"a_mm":{"start":0,"stop":0.3,"step":0.1}}}"#,
        );
        let (code, out, _) = run_args(&["sweep", &spec]);
        assert_eq!(code, 0);
        assert_eq!(out.matches("\"name\"").count(), 4, "{out}");
        assert!(out.contains("\"a_mm\": 0.3"), "{out}");
        assert!(!out.contains("0.30000000000000004"), "{out}");
    }

    #[test]
    fn a_sweep_with_a_repeated_value_exits_2_with_the_stable_code_and_prints_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let spec = file(
            &dir,
            "p.json",
            r#"{"prefix":"x","parameters":{"a_mm":[1,1,2]}}"#,
        );
        let (code, out, err) = run_args(&["sweep", &spec]);
        assert_eq!(code, 2, "{err}");
        assert!(out.is_empty(), "{out}");
        assert!(err.starts_with("error: PHOENIX-DEXP-101: "), "{err}");
        assert_eq!(err.lines().count(), 1, "{err}");
    }
}

#[cfg(test)]
mod output_and_input_tests {
    use super::*;

    /// A writer whose writes fail, as a full disk or a closed pipe.
    struct Broken;

    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "closed",
            ))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// A writer that takes every byte and fails only when it is flushed.
    struct FailsOnFlush(Vec<u8>);

    impl Write for FailsOnFlush {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::Error::other("no room"))
        }
    }

    #[test]
    fn a_write_that_fails_is_kept_and_the_later_ones_fail_too() {
        let mut sink = Broken;
        let mut out = CheckedOut::new(&mut sink);
        assert!(writeln!(out, "first").is_err());
        assert!(writeln!(out, "second").is_err());
        let error = out.finish().unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }

    #[test]
    fn the_flush_at_the_end_is_checked() {
        let mut sink = FailsOnFlush(Vec::new());
        let mut out = CheckedOut::new(&mut sink);
        writeln!(out, "all of it").unwrap();
        assert!(out.finish().is_err());
        let mut fine = Vec::new();
        let mut out = CheckedOut::new(&mut fine);
        writeln!(out, "all of it").unwrap();
        out.finish().unwrap();
        assert_eq!(fine, b"all of it\n");
    }

    #[test]
    fn a_result_that_cannot_be_written_ends_with_the_exit_code_2() {
        // --help and -h are not a wrong use: the usage goes to the normal output
        for flag in ["--help", "-h"] {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            assert_eq!(run(&[flag.to_string()], &mut out, &mut err), 0, "{flag}");
            assert!(!out.is_empty() && err.is_empty(), "{flag}");
        }
        // whatever the command prints, nothing of it can be written: the exit is never 0 or 1 with a result cut short
        let mut err = Vec::new();
        let code = run(
            &["--help".to_string()],
            &mut FailsOnFlush(Vec::new()),
            &mut err,
        );
        assert_eq!(code, 2);
    }

    #[test]
    fn only_a_regular_file_is_read_and_never_more_than_the_limit() {
        let dir = std::env::temp_dir().join(format!("cli-read-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // a folder is not a regular file
        assert!(read_text(&dir, 1024).is_err());
        let file = dir.join("input.json");
        std::fs::write(&file, "x".repeat(100)).unwrap();
        assert!(read_text(&file, 99).is_err());
        assert_eq!(read_text(&file, 100).unwrap().len(), 100);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
