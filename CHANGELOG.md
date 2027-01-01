# Changelog

All notable changes to this project are documented here.

## [Unreleased]

## [0.1.2] - Studies and sweeps that say what they compare

**Fixes:** a study without alternatives is a finding, alternatives of the same name keep their figures, and sweeps end on their last value.

**Report:** the tolerance for equal figures is said in the eight languages.

### Fixed

- A sweep over a range gives the decimals that were asked for and ends on its last value (0 to 0.9 by 0.3 ends on 0.9).
- The report says the tolerance with which figures count as equal, in the eight languages.
- `branches` and `history` warn when the two branches share no operation.
- The documents name the dependency on EH3D-COMMON and no longer say that there is no code; four wrong phrases of the translated README files are corrected.

- **A study without alternatives is a finding (fix):** `check` says `PHOENIX-DEXP-010` and ends with 1.
- **Two alternatives of the same name each show their own figures in the report (fix).**
- **A change of documents only runs the tests (fix),** because they read those documents.

- A zizmor check of the GitHub workflows runs on every pull request and push that changes them; it is advice, only findings of high severity or above fail the run.

## [0.1.1] - The flow between the five traceability programs

### Added

- **`figures`:** the errors, warnings and undecided findings of the verifier's report of an alternative (`report --json`) as a figures file that `collect` reads.
- **An example of the flow between the programs of the suite** (`docs/SUITE_FLOW.md`), with a test of the step of this program.

- **`--help` and `-h` print the usage and end with 0 (fix).** They printed it on the error output as a wrong use (exit code 2), although the convention of the suite says that `--help` ends with 0.

### Changed

- **The documents follow the flow between the programs:** the eight README files, the documents in `docs/` and the repository tree state what the repository does now, with the current numbers of tests and requirements.
- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places); Chinese says "机器" for the machine. The term the suite already used most was taken; no native speaker reviewed it.

## [0.1.0] - Reports, collected figures and history comparison

### Added

- `report` writes the comparison as a document (criteria, every alternative with its figures and place, the tools they come from and the findings) in the eight languages of the suite with `--lang` (en, es, de, fr, it, ja, zh, pt of Portugal). It names no best alternative. The translations have not been reviewed by a native speaker.
- `collect` merges the figures that tools wrote (`{"source": "tool version", "figures": {...}}`) into a study; an unknown alternative or criterion, a missing source or two different figures for one place are refused and nothing is merged.
- `verify` checks that the alternatives of a study are the ones its sweep gives (`PHOENIX-DEXP-007` not in the sweep, `PHOENIX-DEXP-008` missing from the study, `PHOENIX-DEXP-009` other parameters).
- `history` compares two history files of the design as two branches, after checking their numbers, parents and hashes; an edited history is refused with the operation that broke. The format is read from the code of the history tool; no real history has been compared.

### Fixed

- The documents no longer say that branches of a design history cannot be compared.

## [0.0.9] - Shared command kit, one lint block and refreshed documents

### Changed

- Documentation: the At a glance table and the tests badge count the Rust tests together with the base tests, the stack names Rust, and the quick start, testing and build sections describe the Rust code (including that EH3D-COMMON must be cloned beside the repository)

- The status says that `branches` compares two branches and that only their merging is not written; The requirement row of the project status in the eight READMEs gives the numbers of the register of requirements (implemented, prototype and planned).

- The README now starts with the name and e-mail of the author.

- The third-party notices list every dependency of this version again.

- **The lints are the same block in every Rust repository of the suite:** `[workspace.lints.rust]` refuses unsafe code and `[workspace.lints.clippy]` denies the default groups plus `dbg_macro`, `todo` and `unimplemented`; every package takes the block with `[lints] workspace = true`.

- **The checked output, the text of a file printed on one line and the bounded read of an input file come from the shared command kit:** `eh3d-cli-kit` of EH3D-COMMON holds what the command line carried as its own copy; the exit codes are the convention of the whole suite and do not change: 0 done, 1 a check that did not pass, 2 a wrong use or an input that cannot be used.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

## [0.0.8] - Files are read with their size limit held, and a result that cannot be written is told, and two branches of the history of a design can be compared

- **`branches` compares two branches of the history of a design by what each did to each object:** the operations of each branch are read as the history of the design writes them (the hash, the kind, the object and the value after; the other fields are ignored). What the two share from the start is counted, and the rest is grouped by object as only the first branch touched it, only the second, both did the same things in the same order (agree) or both changed it in different ways (conflict, exit code 1). Nothing is merged. The file is refused when a hash is not 64 lower-case hexadecimal digits, an operation has no kind or object, a branch holds an operation twice or a branch is written twice. New setting `max_branch_operations` (1 000 000 by default) bounds the file.
- **12 more tests** of the Rust code for the above, among them a seeded campaign that checks that the comparison of two random branches mirrors when they are swapped. Written on a branch and run on one computer only (`cargo clippy -D warnings` and `cargo test`); nothing has run with a real history.

- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` (the shared copy) fails when a tracked file holds it and asks for an address of the documentation range (192.0.2.0/24).
- **A result that cannot be written ends with the exit code 2:** an error writing the result (a full disk, a closed pipe) was ignored and the program ended with 0 and a JSON cut short; every write and the flush at the end are now checked.
- **An input file is read with its size limit held while it is read:** only a regular file is read (a device or a named pipe is refused) and a file that grows past `max_file_bytes` after its size was looked at is refused instead of being read whole.
- **4 more tests** of the Rust code, for the above.

## [0.0.7] - Repeated values of a sweep are refused

- **The test count in the README is the current one:** the README in the eight languages says 85 tests of the Rust code, as the status page does; the translations have no native review.
- **A list of a sweep with a repeated value is refused:** a list such as `[1, 1, 2]` made alternatives with the same parameters under different names. The sweep now stops with the stable code `PHOENIX-DEXP-101` (and exit code 2 on the command line), naming the parameter and the value; 0 and -0 count as the same value. The byte order mark is still accepted.
- **4 more tests** of the Rust code, for the above: the code and the message, a repeat wherever it is, the same value in two different parameters, and the command line.
- **A range of a sweep never goes above its stop:** `start + i * step` can land a hair above `stop` (a range from 0 to 0.3 in steps of 0.1 ended on 0.30000000000000004), so the last alternative could break a limit that the stop was meant to respect. The last value is now the stop itself.
- **`compare` names no better side for a figure that is not a finite number:** with a figure of not-a-number the comparison said that the second alternative was better.
- **A study, a specification of a sweep or a settings file saved with a byte order mark is read:** editors of Windows put the mark at the start of a UTF-8 file and it was refused.
- **13 more tests** of the Rust code: the range of a sweep from many seeded starts and steps, values that are not finite in a list and in a range, the span of all the numbers, the names of a large grid, figures that are not finite in the front and in the difference, a study of one alternative, the byte order mark in every file, the numbers of the settings and a directory or a file that is not text as input.

## [0.0.6] - Compare and front agree on equal figures and output stays on one line

- **`compare` agrees with `front` about equality:** with `equal_within` above 0, `compare` named a better side for figures that `front` treats as equal. It now says `equal`.
- **1 more test** of the Rust code, for the above.
- **A limit of the tolerance of equality is written down:** with `equal_within` above 0 (default 0) three alternatives can beat each other in a circle, so that none of them is in the non-dominated set and the set can be empty. `docs/STATUS.md` and the eight READMEs say it and one new test shows it. Nothing changes in how alternatives are compared.
- **A name read from a file can no longer forge a line of the output:** line breaks and control characters in the findings and the error messages are printed as spaces. What is compared, hashed and the exit codes do not change.
- **1 more test** of the Rust code, for the above.

## [0.0.5] - Repeated criteria and parameters are refused, and many more tests

- **A criterion, a figure or a parameter written twice is refused:** the last one took the place of the first in silence and changed which alternatives were dominated. This applies to studies and to sweep specifications.
- **A JSON array is no longer read as a study or a sweep:** only an object is.
- **8 more tests** of the Rust code: a study cut at every place, seeded grids with every combination once, the largest sweep and the tolerance never making two alternatives beat each other.
- **More tests, for the shared tools of the base and for the comparison of alternatives:** `tools/test_shared_tools.py` adds 65 tests that run the lessons linter, the workflow check, the CHANGELOG check of a pull request and the banner check on small inputs made by the test itself (findings, baselines, exit codes and the shape of what they print). The Rust code gets 15 more: on five seeded sets somebody is always on the front and nobody beats the one who beats them, the order the alternatives are written in does not change the placements, 600 alternatives are placed without a panic, an alternative that lacks a figure neither beats nor is beaten, the difference names the better one by the direction of each criterion and puts the parameters before the metrics, a text that is not a study is an error and never a panic, the most alternatives is read and one more is not, and a parameter that is not finite is named.
- **The register of requirements names a test for each row:** `docs/REQUIREMENTS.md` has one row for each capability with an identifier (`DEXP-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence (simulator, host-test or none), the test that shows it and its limits; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. `docs/SCOPE.md`, `docs/STATUS.md` and `docs/NOT_YET.md` are rewritten to the same shape and the eight READMEs link the five documents.
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.

## [0.0.4] - Figure and name checks and stricter limits

- **The threat model says what the code already does:** the rows of `docs/THREAT_MODEL.md` that have a mitigation in the code and a test for it are marked `partial` and name the tests and what is still not covered; the rows without either stay `planned`.

- **`front` and `compare` run the check first:** with findings (repeated names, missing figures, figures without a source) they still print their answer but list the findings on the error output and exit with 1, and `compare` of two alternatives with the same parameters and figures says `# equal`. A test covers both.
- **An alternative with a metric that is not finite is incomplete:** it is flagged incomplete and takes no place on the front; before, a diverged value (not a number) left it marked as not dominated.
- **Simulation mode:** add `src/simulation.rs`, a host twin of the tools that compute the figures: a seeded solver (the same seed gives the same study), three injectable failures (crash, figure without a source, figure that is not finite) and a recovery that runs the failed alternatives again. Eight deterministic tests cover them. The manifest now says `evidence: simulator`; nothing has run against the real tools.
- **The check names a figure for a criterion the study does not declare:** `PHOENIX-DEXP-005` is reported when an alternative has a figure whose criterion is not in the study (a typo in the name used to leave the figure out of every comparison without a word).
- **The check names an alternative with an empty name:** `PHOENIX-DEXP-006` is reported for a name that is empty or only blanks, and a test keeps the codes different and in the order of their numbers.
- **A limit of zero bytes in the settings is refused:** `max_file_bytes = 0` is a bad value of its line, as `max_candidates = 0` already was, instead of refusing every input file.

## [0.0.3] - Split CI with a build cache and a pinned Rust toolchain

- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- **The validation of the CI is the reusable one of the documentation hub:** the job `validate` calls `validate.yml` of EH3D-DOCS (pinned by commit) and the check of the CHANGELOG is a job of its own.
- **The Rust jobs keep a cache of the build:** `rust.yml` uses `Swatinem/rust-cache`, pinned by its commit, after the installation of Rust, so a run that changes little does not build the dependencies again.
- **The CI is split in two workflows:** the validation of the repository (manifest, documentation, pictures, tools) stays in `ci.yml` and the Rust jobs move to `rust.yml`, which does not run for a change that only touches Markdown files or pictures, so a change of the documentation no longer builds the code on two systems. The names of the jobs are the same.
- **The Rust toolchain is pinned:** `rust-toolchain.toml` fixes the version of Rust (the same one in every repository of the suite) with `rustfmt` and `clippy`, the workflows install that version and not `stable`, so a new release of Rust cannot turn the CI red by itself.

## [0.0.2] - First release: the library, the command line, the stable error codes and the tests

- Add the library: alternatives of a design with parameters and figures that name their source, compared across criteria with a direction, with the non-dominated set, who beats each of the others, and the difference between two alternatives; no single best alternative is named.
- Add the deterministic parametric sweep (a grid in a fixed order, with a limit on its size) and the stable codes `PHOENIX-DEXP-001` to `PHOENIX-DEXP-004`.
- Add the command line (`check`, `front`, `compare`, `sweep`) and a settings file; run format, lints and tests of the Rust code on Linux and Windows in the CI.
- **Brand:** Add the application icon and the logos of the program.
- **Shared checks updated:** the validator also compares the badge and the Version row of the README with the manifest, fails when one of its checks cannot run, and the CHANGELOG step of the workflow reads the base branch from the environment.
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, and the checkouts keep no credentials.

## [0.0.1] - The base of the repository

- **The base that every repository of the suite has:** the manifest, the README files in eight languages, this changelog, the CI workflow, the issue and pull-request templates, and the shared checks of EH3D-DOCS (the repository check and the drawers of the two README pictures).
- **A planned project, described honestly:** the scope, the requirements (all planned), the relations with other repositories, the threat model, the decisions that apply and the rules for writing code are in `docs/`; there is no code yet.
