<!-- =============================================================================
EH3D-DESIGN-EXPLORER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_DESIGN_EXPLORER_BANNER.svg" alt="EH3D-DESIGN-EXPLORER banner" width="100%">
</p>

# 🛠️ EH3D-DESIGN-EXPLORER

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | 🇮🇹 <b>Italiano</b> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-DESIGN-EXPLORER: confrontare le alternative di un progetto secondo più criteri senza nasconderne alcuna dietro un punteggio unico. Codice iniziale.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-180-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Verifica di onestà - cosa funziona oggi:** una libreria Rust e una riga di comando che leggono un insieme di alternative (parametri e cifre che nominano ciascuna lo strumento e la versione che le ha prodotte) e i criteri con la loro direzione, controllano l'insieme (nomi ripetuti, cifre mancanti, cifre senza fonte, cifre di un criterio che lo studio non dichiara, nomi vuoti), mostrano il posto di ogni alternativa (non dominata, o dominata e da chi, senza indicare un'unica migliore), elencano ciò che differisce tra due alternative e generano la griglia di una scansione parametrica in ordine fisso. Tutto è stato eseguito solo su dati prodotti dai propri test. Non esistono: il calcolo delle cifre (vengono da altri strumenti), l'unione dei rami e qualsiasi ricerca oltre la semplice griglia. Scrive inoltre il confronto come documento nelle otto lingue della suite (`report --lang`), riunisce in uno studio le cifre scritte dagli strumenti (`collect`), verifica che uno studio sia la griglia della sua scansione (`verify`) e confronta due file di cronologia del progetto dopo averne controllato le catene di hash (`history`). Il formato della cronologia è letto secondo il codice dello strumento di cronologia ed è stato provato solo su file scritti dai test. `figures` prende errori, avvisi e risultati non decisi di un'alternativa dal rapporto JSON del verificatore del progetto, come file di valori che `collect` legge.

---

> **Stato di sicurezza funzionale e informatica:** questo repository è ai primi passi e non è un sistema di sicurezza funzionale. Nulla di quanto scritto qui sostituisce i limiti, gli interblocchi e l'arresto di emergenza della macchina e del suo controllore.

## 📋 In breve

| | |
|---|---|
| Versione | `0.1.0` |
| Maturità | Impalcatura |
| Test | 180 |
| Stack tecnologico | Rust, Python 3.10+ |
| Su hardware reale | Non ancora eseguito su hardware |

**Vai a:** [Panoramica](#-panoramica) · [Architettura](#-architettura) · [Avvio rapido](#-avvio-rapido) · [Test](#-test) · [Struttura del repository](#-struttura-del-repository) · [Progetti correlati](#-progetti-correlati)

## 🚦 Stato del progetto

Ogni riga è una parte di questo repository e il semaforo dice a che punto è oggi. È scritta in base a ciò che il repository può mostrare (test, compilazioni, esecuzioni), non a ciò che è previsto.

🟢 Fatto e verificato · 🟡 Funziona, con limiti noti · 🟠 Fatto a metà o non ancora verificato · 🔴 Non fatto o non funzionante

| Area | Stato | Cosa significa qui |
|---|---|---|
| Controlli del repository | 🟡 | Il controllo del repository, quello delle immagini e i 68 test della base girano nella CI e passano. |
| Test | 🟡 | I 112 test del codice Rust e i 68 della base passano su un computer. Usano solo dati prodotti dai test stessi. Includono una simulazione a seme fisso di gli strumenti che calcolano le cifre, con guasti iniettati e ripristino. |
| Hardware reale | 🟠 | Non eseguito su nessuna macchina né scheda: nulla qui è stato provato su hardware. |
| Funzione pianificata | 🟠 | Scritto: le alternative con parametri e cifre con fonte, l'insieme non dominato con chi batte ciascuna delle altre, la differenza tra due alternative e la griglia deterministica. Non scritto: l'unione dei rami e qualsiasi ricerca più intelligente. |
| Requisiti | 🟠 | Dei 39 requisiti, 33 sono implementati, 5 a livello di prototipo e 1 pianificati; nessuno è validato e tutto è stato eseguito solo su dati prodotti dai test. |

## 🎯 Panoramica

* **Cosa esiste:** una libreria e una riga di comando, senza finestra, che controllano un insieme di alternative (`check`), mostrano dove si colloca ciascuna (`front`), elencano le differenze tra due (`compare`) e generano una scansione parametrica (`sweep`). Confronta anche due rami della cronologia di un progetto in base a ciò che ciascuno ha fatto a ogni oggetto (`branches`): un oggetto toccato da un solo ramo, uno trattato allo stesso modo da entrambi, o uno modificato da entrambi in modo diverso (un conflitto); nulla viene unito. `figures` prende errori, avvisi e risultati non decisi di un'alternativa dal rapporto JSON del verificatore del progetto, come file di valori che `collect` legge. **Pianificato:** un tipo di attività del server.

## 🧩 Ruolo in EH3D

EH3D-DESIGN-EXPLORER fa parte della famiglia PHOENIX della EH3D Fabrication Suite. Cosa farà, cosa non farà ancora, i suoi requisiti e le sue relazioni con altri repository sono scritti nella cartella `docs/`.

## 🏛️ Architettura

<p align="center">
  <img src="images/architecture.svg" alt="Architettura di EH3D-DESIGN-EXPLORER: chi lo usa, che cosa contiene e da che cosa dipende" width="100%">
</p>

Come si incastrano le parti di questo repository: chi lo usa, che cosa contiene e da che cosa dipende. L'immagine è disegnata da `docs/architecture.json` e verificata rispetto al codice.

## 🚀 Avvio rapido

Servono Python 3.10 o successivo per i controlli e una toolchain Rust per il codice. Il repository EH3D-COMMON deve essere clonato accanto a questo: i crate condivisi vengono presi da lì tramite percorso.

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

## 🧪 Test

Il codice ha 112 test (`cargo test`) e la base ne ha 68 (`python -I -m unittest discover -s tools -p "test_*.py"`); tutti passano su un computer. La CI esegue il controllo del repository, quello delle immagini, i test della base e, per il codice Rust, il controllo del formato, clippy con gli avvisi trattati come errori e i test su Linux e Windows.

## 🏗️ Compilazione e rilascio

La versione sta nel file `VERSION` e in `eh3d.project.json`, e ogni versione ha la sua voce in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compila la libreria e il programma `eh3d-design-explorer`; le versioni vengono pubblicate su GitHub.

## 📂 Struttura del repository

<p align="center">
  <img src="images/repository-structure.svg" alt="Struttura del repository EH3D-DESIGN-EXPLORER" width="100%">
</p>

<details>
<summary>Versione testuale dell'albero</summary>

```text
EH3D-DESIGN-EXPLORER/
├── docs/
│   ├── architecture.json structure.json         i dati delle due immagini
│   ├── SCOPE.md REQUIREMENTS.md                 l'ambito e il registro dei requisiti con il test di ciascuno
│   ├── DEPENDENCIES.md THREAT_MODEL.md          relazioni con altri repository e modello delle minacce
│   ├── DECISIONS.md STATUS.md                   decisioni applicabili qui e stato onesto
│   ├── NOT_YET.md RULES.md                      idee per dopo e regole per scrivere il codice
│   ├── SUITE_FLOW.md                            un progetto di esempio attraverso cinque programmi
│   └── adr/                                     i registri delle decisioni accettate
├── AGENTS.md                                    regole per chi modifica il repository
├── src/                                         la libreria e la riga di comando
├── tests/                                       test, tra cui requisiti e flusso
├── Cargo.toml Cargo.lock deny.toml              pacchetto Rust e politica delle dipendenze
├── rust-toolchain.toml                          la toolchain Rust fissata
├── tools/                                       il controllo del repository, i suoi test e gli strumenti delle immagini
├── images/                                      banner e le immagini di Architettura e Struttura del repository
├── .github/                                     workflow di CI e della dashboard, modelli di issue e pull request
├── eh3d.project.json                            manifesto: versione, ruolo, maturità e comando di compilazione
├── VERSION                                      la versione del repository
├── CHANGELOG.md                                 cosa è cambiato in ogni versione
├── SECURITY.md SUPPORT.md                       come segnalare una vulnerabilità e dove chiedere
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   come contribuire, codice di condotta e licenza
```

</details>

## 🗺️ Roadmap e limiti noti

**Limiti noti oggi**

* Con l'impostazione `equal_within` maggiore di 0 (predefinito 0, esatto) tre alternative possono superarsi in cerchio: nessuna delle tre è allora non dominata e il fronte può restare vuoto.
* Codice iniziale: eseguito solo su dati dei propri test; non calcola alcuna cifra, non applica alcuna modifica a un progetto e non avvia alcun lavoro.

**Prossimi passi**

* Attendere che i contratti da cui dipende questo progetto siano accettati (vedi `docs/DEPENDENCIES.md`), poi scrivere la prima versione con test e sostituire le righe di stato con risultati reali.

## 🌍 Lingue

Il README e i testi esistono in inglese, spagnolo, francese, italiano, tedesco, cinese, giapponese e portoghese europeo.

## 🔗 Progetti correlati

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): la mappa della suite, la sua architettura, le convenzioni e i controlli condivisi
* Relazioni pianificate, non ancora costruite (EH3D-PHOENIX-PCB, EH3D-DESIGN-HISTORY, EH3D-DESIGN-VERIFIER, EH3D-THERMAL-LAB, EH3D-MANUFACTURING-PROFILE): vedi [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Documentazione

* [Le convenzioni della suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Registro delle modifiche](CHANGELOG.md)
* [Ambito](docs/SCOPE.md): a cosa serve il programma, cosa non farà e cosa non decide mai.
* [Requisiti](docs/REQUIREMENTS.md): il registro delle capacità, lo stato di ciascuna e il test che la mostra.
* [Stato](docs/STATUS.md): cosa esiste, cosa manca e cosa è ancora aperto.
* [Non ancora](docs/NOT_YET.md): buone idee lasciate fuori da questa versione.
* [Flusso tra i programmi](docs/SUITE_FLOW.md): un progetto di esempio attraverso cinque programmi della suite, passo per passo.
* [Regole per modificare il repository](AGENTS.md): le regole per chi modifica il repository.

## 🤝 Contribuire e comunità

* Prima di una pull request esegui `python -I tools/ci_validate.py` e i test della base: tutto deve passare. Vedi [CONTRIBUTING.md](CONTRIBUTING.md) e il [codice di condotta](CODE_OF_CONDUCT.md).
* Il README esiste in otto lingue: una modifica al testo si fa in tutti e otto i file, e le due immagini sono disegnate da `docs/architecture.json` e `docs/structure.json` con `tools/make_architecture.py` e `tools/make_structure.py`.
* Segnala una vulnerabilità in privato: [SECURITY.md](SECURITY.md). Domande, idee e segnalazioni: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTORE

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENZA

Software: GPL-3.0-or-later. Vedi [LICENSE](LICENSE). I progetti hardware della suite usano la CERN OHL-S.
