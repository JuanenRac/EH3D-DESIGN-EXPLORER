<!-- =============================================================================
EH3D-DESIGN-EXPLORER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_DESIGN_EXPLORER_BANNER.svg" alt="EH3D-DESIGN-EXPLORER banner" width="100%">
</p>

# 🛠️ EH3D-DESIGN-EXPLORER

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | 🇩🇪 <b>Deutsch</b> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-DESIGN-EXPLORER: die Alternativen eines Entwurfs nach mehreren Kriterien vergleichen, ohne eine hinter einer einzigen Punktzahl zu verstecken. Früher Code.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-180-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Ehrlichkeitscheck - was heute tatsächlich läuft:** eine Rust-Bibliothek und eine Befehlszeile, die eine Menge von Alternativen (Parameter und Zahlen, die jeweils Werkzeug und Version ihrer Herkunft nennen) und die Kriterien mit ihrer Richtung lesen, die Menge prüfen (doppelte Namen, fehlende Zahlen, Zahlen ohne Quelle, Zahlen für ein nicht deklariertes Kriterium, leere Namen), den Platz jeder Alternative zeigen (nicht dominiert, oder dominiert und von wem, ohne eine einzige beste zu nennen), den Unterschied zwischen zwei Alternativen auflisten und das Raster eines Parameterdurchlaufs in fester Reihenfolge erzeugen. Alles lief nur mit Daten der eigenen Tests. Es fehlen: die Berechnung der Zahlen (sie kommen von anderen Werkzeugen), das Zusammenführen von Zweigen und jede Suche jenseits des einfachen Rasters. Außerdem schreibt es den Vergleich als Dokument in den acht Sprachen der Suite (`report --lang`), führt die von Werkzeugen geschriebenen Zahlen in eine Studie zusammen (`collect`), prüft, dass eine Studie das Raster ihres Durchlaufs ist (`verify`), und vergleicht zwei Historiendateien des Entwurfs, nachdem es ihre Hash-Ketten geprüft hat (`history`). Das Historienformat ist nach dem Code des Historienwerkzeugs gelesen und nur mit Dateien erprobt, die die Tests geschrieben haben. `figures` übernimmt Fehler, Warnungen und unentschiedene Befunde einer Alternative aus dem JSON-Bericht des Design-Prüfers als Kennzahlendatei, die `collect` liest.

---

> **Stand von Sicherheit und IT-Sicherheit:** dieses Repository steht am Anfang und ist kein Sicherheitssystem (Safety). Nichts hier Geschriebenes ersetzt die Grenzen, Verriegelungen und den Not-Aus der Maschine und ihrer Steuerung.

## 📋 Auf einen Blick

| | |
|---|---|
| Version | `0.1.1` |
| Reifegrad | Gerüst |
| Tests | 180 |
| Technologie-Stack | Rust, Python 3.10+ |
| Auf echter Hardware | Noch nicht auf Hardware ausgeführt |

**Springe zu:** [Überblick](#-überblick) · [Architektur](#-architektur) · [Schnellstart](#-schnellstart) · [Tests](#-tests) · [Struktur des Repositorys](#-struktur-des-repositorys) · [Verwandte Projekte](#-verwandte-projekte)

## 🚦 Projektstatus

Jede Zeile ist ein Teil dieses Repositorys, und die Ampel sagt, wie weit er heute ist. Sie beruht auf dem, was das Repository zeigen kann (Tests, Builds, Läufe), nicht auf dem, was geplant ist.

🟢 Fertig und überprüft · 🟡 Funktioniert, mit bekannten Grenzen · 🟠 Teilweise fertig oder noch nicht überprüft · 🔴 Nicht gemacht oder funktioniert nicht

| Bereich | Stand | Was das hier bedeutet |
|---|---|---|
| Repository-Prüfungen | 🟡 | Die Repository-Prüfung, die Prüfung der Bilder und die 68 Tests der Basis laufen in der CI und bestehen. |
| Tests | 🟡 | Die 112 Tests des Rust-Codes und die 68 der Basis bestehen auf einem Rechner. Sie verwenden nur Daten der Tests selbst. Dazu gehört eine Simulation mit festem Seed für die Werkzeuge, die die Kennzahlen berechnen, mit eingespeisten Fehlern und Wiederherstellung. |
| Echte Hardware | 🟠 | Auf keiner Maschine und keiner Platine ausgeführt: nichts hier wurde auf Hardware ausprobiert. |
| Geplante Funktion | 🟠 | Geschrieben: die Alternativen mit Parametern und Zahlen mit Quelle, die nicht dominierte Menge mit der Angabe, wer jede andere schlägt, der Unterschied zwischen zwei Alternativen und das deterministische Raster. Nicht geschrieben: das Zusammenführen von Zweigen und jede klügere Suche. |
| Anforderungen | 🟠 | Von den 39 Anforderungen sind 33 umgesetzt, 5 im Prototyp und 1 geplant; keine ist validiert, und alles lief bisher nur mit von den Tests erzeugten Daten. |

## 🎯 Überblick

* **Was es gibt:** eine Bibliothek und eine Befehlszeile ohne Fenster, die eine Menge von Alternativen prüfen (`check`), zeigen, wo jede steht (`front`), die Unterschiede zwischen zwei auflisten (`compare`) und einen Parameterdurchlauf erzeugen (`sweep`). Es vergleicht auch zwei Zweige der Historie eines Entwurfs danach, was jeder mit jedem Objekt getan hat (`branches`): ein Objekt, das nur ein Zweig berührte, eines, das beide gleich behandelten, oder eines, das beide verschieden änderten (ein Konflikt); nichts wird zusammengeführt. `figures` übernimmt Fehler, Warnungen und unentschiedene Befunde einer Alternative aus dem JSON-Bericht des Design-Prüfers als Kennzahlendatei, die `collect` liest. **Geplant:** eine Art Serveraufgabe.

## 🧩 Rolle in EH3D

EH3D-DESIGN-EXPLORER gehört zur PHOENIX-Familie der EH3D Fabrication Suite. Was es tun wird, was es noch nicht tun wird, seine Anforderungen und seine Beziehungen zu anderen Repositories stehen im Ordner `docs/`.

## 🏛️ Architektur

<p align="center">
  <img src="images/architecture.svg" alt="Architektur von EH3D-DESIGN-EXPLORER: wer es nutzt, was es enthält und wovon es abhängt" width="100%">
</p>

Wie die Teile dieses Repositorys zusammenpassen: wer es nutzt, was es enthält und wovon es abhängt. Das Bild wird aus `docs/architecture.json` gezeichnet und gegen den Code geprüft.

## 🚀 Schnellstart

Für die Prüfungen brauchst du Python 3.10 oder neuer, für den Code eine Rust-Toolchain. Das Repository EH3D-COMMON muss neben diesem geklont sein: die gemeinsamen Crates werden von dort über den Pfad bezogen.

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

## 🧪 Tests

Der Code hat 112 Tests (`cargo test`), die Basis hat 68 (`python -I -m unittest discover -s tools -p "test_*.py"`); alle bestehen auf einem Rechner. Die CI führt die Repository-Prüfung, die Prüfung der Bilder, die Tests der Basis und für den Rust-Code die Formatprüfung, clippy mit Warnungen als Fehlern und die Tests unter Linux und Windows aus.

## 🏗️ Build und Veröffentlichung

Die Version steht in der Datei `VERSION` und in `eh3d.project.json`, und jede Version hat ihren Eintrag in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` baut die Bibliothek und das Programm `eh3d-design-explorer`; Releases werden auf GitHub veröffentlicht.

## 📂 Struktur des Repositorys

<p align="center">
  <img src="images/repository-structure.svg" alt="Struktur des Repositorys EH3D-DESIGN-EXPLORER" width="100%">
</p>

<details>
<summary>Textversion des Baums</summary>

```text
EH3D-DESIGN-EXPLORER/
├── docs/
│   ├── architecture.json structure.json         die Daten der beiden Bilder
│   ├── SCOPE.md REQUIREMENTS.md                 der Umfang und das Anforderungsregister mit dem Test jeder Anforderung
│   ├── DEPENDENCIES.md THREAT_MODEL.md          Beziehungen zu anderen Repositories und Bedrohungsmodell
│   ├── DECISIONS.md STATUS.md                   hier geltende Entscheidungen und ehrlicher Status
│   ├── NOT_YET.md RULES.md                      Ideen für später und Regeln zum Schreiben von Code
│   ├── SUITE_FLOW.md                            ein Beispielprojekt durch fünf Programme
│   └── adr/                                     die angenommenen Entscheidungsprotokolle
├── AGENTS.md                                    Regeln für alle, die das Repository ändern
├── src/                                         die Bibliothek und die Befehlszeile
├── tests/                                       Tests, auch für Anforderungen und Ablauf
├── Cargo.toml Cargo.lock deny.toml              Rust-Paket und Richtlinie der Abhängigkeiten
├── rust-toolchain.toml                          die festgelegte Rust-Toolchain
├── tools/                                       die Repository-Prüfung, ihre Tests und die Bild-Werkzeuge
├── images/                                      Banner und die Bilder von Architektur und Repository-Struktur
├── .github/                                     CI- und Dashboard-Workflows, Vorlagen für Issues und Pull Requests
├── eh3d.project.json                            Manifest: Version, Rolle, Reifegrad und Build-Befehl
├── VERSION                                      die Version des Repositorys
├── CHANGELOG.md                                 was sich in jeder Version geändert hat
├── SECURITY.md SUPPORT.md                       Schwachstellen melden und Fragen stellen
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   Mitwirken, Verhaltenskodex und Lizenz
```

</details>

## 🗺️ Roadmap und bekannte Grenzen

**Bekannte Grenzen heute**

* Mit der Einstellung `equal_within` über 0 (Standard 0, exakt) können sich drei Alternativen im Kreis übertreffen: Keine der drei ist dann nicht dominiert, und die Front kann leer sein.
* Früher Code: nur mit Daten der eigenen Tests ausgeführt; er berechnet keine Zahl selbst, wendet keine Änderung auf einen Entwurf an und startet keinen Auftrag.

**Als Nächstes**

* Warten, bis die Verträge, von denen dieses Projekt abhängt, akzeptiert sind (siehe `docs/DEPENDENCIES.md`), dann die erste Version mit Tests schreiben und die Statuszeilen durch echte Ergebnisse ersetzen.

## 🌍 Sprachen

README und Texte gibt es auf Englisch, Spanisch, Französisch, Italienisch, Deutsch, Chinesisch, Japanisch und europäischem Portugiesisch.

## 🔗 Verwandte Projekte

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): die Karte der Suite, ihre Architektur, die Konventionen und die gemeinsamen Prüfungen
* Geplante Beziehungen, noch nicht gebaut (EH3D-PHOENIX-PCB, EH3D-DESIGN-HISTORY, EH3D-DESIGN-VERIFIER, EH3D-THERMAL-LAB, EH3D-MANUFACTURING-PROFILE): siehe [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Dokumentation

* [Die Konventionen der Suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Änderungsprotokoll](CHANGELOG.md)
* [Umfang](docs/SCOPE.md): wofür das Programm da ist, was es nicht tut und was es nie entscheidet.
* [Anforderungen](docs/REQUIREMENTS.md): das Register der Fähigkeiten, der Stand jeder einzelnen und der Test, der sie zeigt.
* [Stand](docs/STATUS.md): was es gibt, was fehlt und was noch offen ist.
* [Noch nicht](docs/NOT_YET.md): gute Ideen, die in dieser Version fehlen.
* [Ablauf zwischen den Programmen](docs/SUITE_FLOW.md): ein Beispielprojekt durch fünf Programme der Suite, Schritt für Schritt.
* [Regeln für Änderungen am Repository](AGENTS.md): die Regeln für alle, die das Repository ändern.

## 🤝 Mitwirken und Community

* Führe vor einem Pull Request `python -I tools/ci_validate.py` und die Tests der Basis aus: alles muss bestehen. Siehe [CONTRIBUTING.md](CONTRIBUTING.md) und den [Verhaltenskodex](CODE_OF_CONDUCT.md).
* Das README gibt es in acht Sprachen: Eine Textänderung wird in allen acht Dateien gemacht, und die beiden Bilder werden aus `docs/architecture.json` und `docs/structure.json` mit `tools/make_architecture.py` und `tools/make_structure.py` gezeichnet.
* Melde eine Schwachstelle privat: [SECURITY.md](SECURITY.md). Fragen, Ideen und Meldungen: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LIZENZ

Software: GPL-3.0-or-later. Siehe [LICENSE](LICENSE). Die Hardware-Entwürfe der Suite verwenden die CERN OHL-S.
