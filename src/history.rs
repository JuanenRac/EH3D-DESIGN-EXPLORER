// =============================================================================
// EH3D-DESIGN-EXPLORER - src/history.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! Two history files of EH3D-DESIGN-HISTORY read as they are written, checked and compared as two branches.
//!
//! A history is `{"entries": [...], "states": {...}}`; each entry has its number, the hash of the one before and the SHA-256 of its own content. The chain is
//! checked before anything is compared: a number out of place, a parent that is not the hash before or a content that does not give its hash is refused, so a
//! history that was edited by hand is never compared as if it were whole. The format is read here; the program that writes it is not run.

use crate::branches::{BranchComparison, Branches, Operation};
use crate::config::Config;
use crate::error::DexpError;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    seq: u64,
    parent: String,
    kind: String,
    object: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    before: Option<String>,
    #[serde(default)]
    after: Option<String>,
    hash: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct History {
    #[serde(default)]
    entries: Vec<Entry>,
    /// The named states do not take part in the comparison.
    #[allow(dead_code)]
    #[serde(default)]
    states: BTreeMap<String, String>,
}

/// The operations of a history file, after its chain was checked.
pub fn operations(text: &str, config: &Config) -> Result<Vec<Operation>, DexpError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if !text.trim_start().starts_with('{') {
        return Err(DexpError::BadJson("a JSON object was expected".into()));
    }
    let history: History =
        serde_json::from_str(text).map_err(|e| DexpError::BadJson(e.to_string()))?;
    if history.entries.len() > config.max_branch_operations {
        return Err(DexpError::TooLarge {
            what: "branch operations",
        });
    }
    let mut parent = String::new();
    let mut out = Vec::with_capacity(history.entries.len());
    for (index, e) in history.entries.into_iter().enumerate() {
        let number = index as u64 + 1;
        let content =
            serde_json::json!([e.seq, e.parent, e.kind, e.object, e.summary, e.before, e.after])
                .to_string();
        let hash: String = Sha256::digest(content.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let broken = if e.seq != number {
            Some("its number is out of place")
        } else if e.parent != parent {
            Some("its parent is not the operation before it")
        } else if e.hash != hash {
            Some("its content does not give its hash")
        } else {
            None
        };
        if let Some(why) = broken {
            return Err(DexpError::BadInput(format!(
                "operation {number} of the history: {why}"
            )));
        }
        parent = hash;
        out.push(Operation {
            hash: e.hash,
            kind: e.kind,
            object: e.object,
            after: e.after,
        });
    }
    Ok(out)
}

/// Compare two history files by name (the names are only used in the answer).
pub fn compare(
    first: (&str, &str),
    second: (&str, &str),
    config: &Config,
) -> Result<BranchComparison, DexpError> {
    if first.0 == second.0 {
        return Err(DexpError::BadInput(
            "the two histories need different names".into(),
        ));
    }
    let set = Branches {
        branches: BTreeMap::from([
            (first.0.to_string(), operations(first.1, config)?),
            (second.0.to_string(), operations(second.1, config)?),
        ]),
    };
    set.compare(first.0, second.0)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The first operation of a history, with the hash computed outside this program (SHA-256 of the compact JSON list of its content).
    pub(crate) const FIRST_HASH: &str =
        "692690d8e551d7a945866bf32508d780ce61bdcae37bc59987fddbda80428459";

    /// A history of one or two operations on R1 and then on `object`.
    pub(crate) fn history(object: &str, after: &str) -> String {
        let second = serde_json::json!([2, FIRST_HASH, "component-moved", object, "", null, after]);
        let hash: String = Sha256::digest(second.to_string().as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        serde_json::json!({"entries": [
            {"seq": 1, "parent": "", "kind": "component-moved", "object": "R1", "summary": "", "before": null, "after": "1", "hash": FIRST_HASH},
            {"seq": 2, "parent": FIRST_HASH, "kind": "component-moved", "object": object, "summary": "", "before": null, "after": after, "hash": hash}
        ], "states": {}})
        .to_string()
    }

    #[test]
    fn two_history_files_are_compared_after_their_chains_are_checked() {
        let (a, b) = (history("C1", "5"), history("C1", "6"));
        let c = compare(("main", &a), ("work", &b), &Config::default()).unwrap();
        assert_eq!((c.common, c.conflicts), (1, 1));
        let other = history("C2", "6");
        let c = compare(("main", &a), ("work", &other), &Config::default()).unwrap();
        assert_eq!((c.common, c.conflicts), (1, 0));
    }

    #[test]
    fn an_edited_history_is_refused_with_the_operation_that_broke() {
        let good = history("C1", "5");
        let why = |text: &str| {
            operations(text, &Config::default())
                .unwrap_err()
                .to_string()
        };
        assert!(why(&good.replace("\"5\"", "\"9\"")).contains("operation 2"));
        assert!(why(&good.replace("\"R1\"", "\"R9\"")).contains("operation 1"));
        assert!(why(&good.replace("\"seq\":2", "\"seq\":3")).contains("out of place"));
        assert!(why("[]").contains("JSON object"));
        let small = Config {
            max_branch_operations: 1,
            ..Config::default()
        };
        assert!(operations(&good, &small).is_err());
    }
}
