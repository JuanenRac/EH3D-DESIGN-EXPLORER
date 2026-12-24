<!-- =============================================================================
EH3D-DESIGN-EXPLORER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_DESIGN_EXPLORER_BANNER.svg" alt="EH3D-DESIGN-EXPLORER banner" width="100%">
</p>

# 🛠️ EH3D-DESIGN-EXPLORER

<p align="center">🇺🇸 <b>English</b> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-DESIGN-EXPLORER: compare the alternatives of a design across several criteria without hiding any behind a single score. Early code.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-180-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Honesty check - what actually runs today:** a Rust library and a command line that read a set of alternatives (parameters, and figures that each name the tool and version that produced them) and the criteria with their direction, check the set (repeated names, missing figures, figures without a source, figures for a criterion the study does not declare, empty names), show the place of every alternative (non-dominated, or dominated and by whom, with no single best named), list what differs between two alternatives and generate the grid of a parametric sweep in a fixed order. All of it has run only on data made by its own tests. What does not exist: the computation of the figures (they come from other tools), the merging of branches and any search beyond the plain grid. It also writes the comparison as a document in the eight languages of the suite (`report --lang`), merges the figures that tools wrote into a study (`collect`), checks that a study is the grid of its sweep (`verify`) and compares two history files of the design after checking their chains of hashes (`history`). The history format is read from the code of the history tool and has only been tried on files written by the tests. `figures` takes the errors, warnings and undecided findings of an alternative from the design verifier's JSON report of it, as a figures file that `collect` reads.

---

> **Safety and security status:** this repository is at its first steps and is not a safety system. Nothing written here replaces the limits, interlocks and emergency stop of the machine and its controller.

## 📋 At a glance

| | |
|---|---|
| Version | `0.1.1` |
| Maturity | Scaffolding |
| Tests | 180 |
| Stack | Rust, Python 3.10+ |
| On real hardware | Not run on hardware yet |

**Jump to:** [Overview](#-overview) · [Architecture](#-architecture) · [Quick start](#-quick-start) · [Testing](#-testing) · [Repository Structure](#-repository-structure) · [Related Projects](#-related-projects)

## 🚦 Project status

Each line is one part of this repository and the light says how far it is today. It is written from what the repository can show (tests, builds, runs), not from what is planned.

🟢 Done and verified · 🟡 Works, with known limits · 🟠 Partly done or not verified yet · 🔴 Not done or not working

| Area | State | What it means here |
|---|---|---|
| Repository checks | 🟡 | The repository check, the check of the pictures and the 68 tests of the base run in CI and pass. |
| Tests | 🟡 | 112 tests of the Rust code and the 68 of the base pass on a computer. They use only data made by the tests themselves. They include a seeded simulation of the tools that compute the figures with injected faults and recovery. |
| Real hardware | 🟠 | Not run on any machine or board: nothing here has been tried on hardware. |
| Planned function | 🟠 | Written: the alternatives with parameters and sourced figures, the non-dominated set with who beats each of the others, the difference between two alternatives and the deterministic grid. Not written: the merging of branches and any smarter search. |
| Requirements | 🟠 | Of the 39 requirements, 33 are implemented, 5 are at prototype and 1 are planned; none is validated, and everything has only run on data made by the tests. |

## 🎯 Overview

* **What exists:** a library and a command line, without a window, that check a set of alternatives (`check`), show where each one stands (`front`), list the differences between two (`compare`) and generate a parametric sweep (`sweep`). It also compares two branches of the history of a design by what each did to each object (`branches`): an object only one branch touched, one both treated the same way, or one both changed in different ways (a conflict); nothing is merged. `figures` takes the errors, warnings and undecided findings of an alternative from the design verifier's JSON report of it, as a figures file that `collect` reads. **Planned:** a kind of server task.

## 🧩 Role in EH3D

EH3D-DESIGN-EXPLORER is part of the PHOENIX family of the EH3D Fabrication Suite. What it will do, what it will not do yet, its requirements and its relations with other repositories are written in the `docs/` folder.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-DESIGN-EXPLORER architecture: who uses it, what it holds and what it depends on" width="100%">
</p>

How the parts of this repository fit together: who uses it, what it holds and what it depends on. The picture is drawn from `docs/architecture.json` and checked against the code.

## 🚀 Quick start

You need Python 3.10 or newer for the checks and a Rust toolchain for the code. The repository EH3D-COMMON must be cloned beside this one: the shared crates are taken from it by path.

```bash
cargo build --release
cargo test
cargo run -- check <study.json>
cargo run -- figures <alternative> <report.json>
python -I tools/ci_validate.py
python -I tools/make_architecture.py --check
python -I tools/make_structure.py --check --readmes
python -I -m unittest discover -s tools -p "test_*.py"
```

## 🧪 Testing

The code has 112 tests (`cargo test`) and the base has 68 (`python -I -m unittest discover -s tools -p "test_*.py"`); all pass on a computer. The CI runs the repository check, the check of the pictures, the tests of the base and, for the Rust code, the format check, clippy with warnings as errors and the tests on Linux and Windows.

## 🏗️ Build & Release

The version lives in the `VERSION` file and in `eh3d.project.json`, and each version has its entry in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` builds the library and the `eh3d-design-explorer` program; releases are published on GitHub.

## 📂 Repository Structure

<p align="center">
  <img src="images/repository-structure.svg" alt="Repository structure of EH3D-DESIGN-EXPLORER" width="100%">
</p>

<details>
<summary>Text version of the tree</summary>

```text
EH3D-DESIGN-EXPLORER/
├── docs/
│   ├── architecture.json structure.json         the data of the two pictures
│   ├── SCOPE.md REQUIREMENTS.md                 the scope, and the register of requirements with the test of each
│   ├── DEPENDENCIES.md THREAT_MODEL.md          relations with other repositories and the threat model
│   ├── DECISIONS.md STATUS.md                   decisions that apply here and the honest status
│   ├── NOT_YET.md RULES.md                      ideas left for later and rules for writing code
│   ├── SUITE_FLOW.md                            one example project through five programs
│   └── adr/                                     the accepted decision records
├── AGENTS.md                                    rules for anyone who changes the repository
├── src/                                         the library and the command line
├── tests/                                       tests, among them requirements and the flow
├── Cargo.toml Cargo.lock deny.toml              Rust package and policy of the dependencies
├── rust-toolchain.toml                          the pinned Rust toolchain
├── tools/                                       the repository check, its tests and the picture tools
├── images/                                      banner and the Architecture and Repository Structure pictures
├── .github/                                     CI and dashboard workflows, issue and pull-request templates
├── eh3d.project.json                            manifest: version, role, maturity and build command
├── VERSION                                      the version of the repository
├── CHANGELOG.md                                 what changed in each version
├── SECURITY.md SUPPORT.md                       how to report a vulnerability and where to ask
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   how to contribute, the code of conduct and the licence
```

</details>

## 🗺️ Roadmap & Known limits

**Known limits today**

* With the setting `equal_within` above 0 (default 0, exact) three alternatives can beat each other in a circle: none of the three is then non-dominated and the front can be empty.
* Early code: it has only run on data made by its own tests; it computes no figure itself, applies no change to a design and starts no job.

**Next**

* Wait until the contracts this project depends on are accepted (see `docs/DEPENDENCIES.md`), then write the first version with tests and replace the status rows with real results.

## 🌍 Languages

README and texts exist in English, Spanish, French, Italian, German, Chinese, Japanese and European Portuguese.

## 🔗 Related Projects

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): the map of the suite, its architecture, the conventions and the shared checks
* Planned relations, not built yet (EH3D-PHOENIX-PCB, EH3D-DESIGN-HISTORY, EH3D-DESIGN-VERIFIER, EH3D-THERMAL-LAB, EH3D-MANUFACTURING-PROFILE): see [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Documentation

* [The conventions of the suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Changelog](CHANGELOG.md)
* [Scope](docs/SCOPE.md): what the program is for, what it will not do and what it never decides.
* [Requirements](docs/REQUIREMENTS.md): the register of capabilities, the state of each and the test that shows it.
* [Status](docs/STATUS.md): what exists, what is missing and what is still open.
* [Not yet](docs/NOT_YET.md): good ideas that are left out of this version.
* [Flow between the programs](docs/SUITE_FLOW.md): one example project through five programs of the suite, step by step.
* [Rules for changing the repository](AGENTS.md): the rules for anyone who changes the repository.

## 🤝 Contributing & Community

* Before a pull request run `python -I tools/ci_validate.py` and the tests of the base: all must pass. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
* The README exists in eight languages: a change to the text is made in all eight files, and the two pictures are drawn from `docs/architecture.json` and `docs/structure.json` by `tools/make_architecture.py` and `tools/make_structure.py`.
* Report a vulnerability privately: [SECURITY.md](SECURITY.md). Questions, ideas and reports: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTHOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENSE

Software: GPL-3.0-or-later. See [LICENSE](LICENSE). Hardware designs of the suite use CERN OHL-S.
