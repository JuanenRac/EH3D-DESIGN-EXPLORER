// =============================================================================
// EH3D-DESIGN-EXPLORER - tests/flow.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The third step of the example of `docs/SUITE_FLOW.md`: the reports of EH3D-DESIGN-VERIFIER become the figures of the two revisions, and the study that
//! the laboratory reads. The histories of EH3D-DESIGN-HISTORY are compared as they were written.

use eh3d_design_explorer::cli::run;
use std::path::PathBuf;

fn data(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data")
        .join("flow")
        .join(name)
        .to_str()
        .unwrap()
        .to_string()
}

fn call(list: &[&str]) -> (i32, String, String) {
    let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&args, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

fn expected(name: &str) -> String {
    std::fs::read_to_string(data(name)).unwrap()
}

#[test]
fn the_reports_of_the_verifier_become_the_study_of_the_two_revisions() {
    let work = tempfile::tempdir().unwrap();
    let mut files = Vec::new();
    for revision in ["r1", "r2"] {
        let report = data(&format!("report-{revision}.json"));
        let (code, figures, err) = call(&["figures", revision, &report]);
        assert_eq!(code, 0, "{err}");
        assert_eq!(figures, expected(&format!("figures-{revision}.json")));
        let file = work.path().join(format!("figures-{revision}.json"));
        std::fs::write(&file, figures).unwrap();
        files.push(file.to_str().unwrap().to_string());
    }
    let (code, study, err) = call(&["collect", &data("study.json"), &files[0], &files[1]]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(study, expected("study-collected.json"));
    let (code, front, err) = call(&["front", &data("study-collected.json")]);
    assert_eq!(code, 0, "{err}");
    assert!(front.contains("r2"), "{front}");
}

#[test]
fn the_histories_of_the_example_are_compared_after_their_chains_are_checked() {
    let (code, out, err) = call(&["history", &data("history-r1.json"), &data("history.json")]);
    assert_eq!(code, 0, "{out}{err}");
}

#[test]
fn a_report_with_an_area_not_run_gives_no_figures() {
    let work = tempfile::tempdir().unwrap();
    let file = work.path().join("report.json");
    let text = expected("report-r2.json").replace(
        "\"problems\": []",
        "\"problems\": [{\"code\": \"PHOENIX-DVER-005\", \"message\": \"x\"}]",
    );
    std::fs::write(&file, text).unwrap();
    let (code, out, _) = call(&["figures", "r2", file.to_str().unwrap()]);
    assert_eq!((code, out.as_str()), (2, ""));
    assert_eq!(call(&["figures", " ", &data("report-r2.json")]).0, 2);
    assert_eq!(call(&["figures", "r2", &data("study.json")]).0, 2);
}
