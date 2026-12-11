// =============================================================================
// EH3D-DESIGN-EXPLORER - src/branches.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The comparison of two branches of the history of a design, by what each one did to each object.
//!
//! A branch is a list of operations (oldest first) as EH3D-DESIGN-HISTORY writes them: each has a hash, a kind and the stable identity of its object, and may carry
//! the value after. Two branches share the operations they have in common from the start (the same hash in the same place); after that, what each did is grouped by
//! object: an object only one branch touched is a difference that cannot clash, an object both touched in the same way agrees, and an object both touched in
//! different ways is a conflict that a person has to look at. Nothing here merges anything.

use crate::config::Config;
use crate::error::DexpError;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// One operation of a branch. Fields that this comparison does not use (the number, the parent, the summary) are accepted and ignored, so the history of the
/// design can be given as it is.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Operation {
    /// The SHA-256 of the operation (64 lower-case hexadecimal digits).
    pub hash: String,
    /// What happened, such as `component-moved`.
    pub kind: String,
    /// The stable identity of the object it concerns.
    pub object: String,
    /// The value after, as text.
    #[serde(default)]
    pub after: Option<String>,
}

/// The branches of a design: the name of each and its operations.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Branches {
    /// The branches by name.
    #[serde(deserialize_with = "unique_map")]
    pub branches: BTreeMap<String, Vec<Operation>>,
}

/// A JSON object read as a map that refuses a key written twice: the last branch of a name would take the place of the others without a word.
fn unique_map<'de, D, V>(deserializer: D) -> Result<BTreeMap<String, V>, D::Error>
where
    D: serde::Deserializer<'de>,
    V: Deserialize<'de>,
{
    struct Unique<V>(std::marker::PhantomData<V>);
    impl<'de, V: Deserialize<'de>> serde::de::Visitor<'de> for Unique<V> {
        type Value = BTreeMap<String, V>;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("an object")
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> Result<Self::Value, A::Error> {
            let mut out = BTreeMap::new();
            while let Some((key, value)) = map.next_entry::<String, V>()? {
                if out.contains_key(&key) {
                    return Err(serde::de::Error::custom(format!(
                        "the key `{key}` is written twice"
                    )));
                }
                out.insert(key, value);
            }
            Ok(out)
        }
    }
    deserializer.deserialize_map(Unique(std::marker::PhantomData))
}

/// How the two branches stand on one object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Class {
    /// Only the first branch touched it after they separated.
    OnlyFirst,
    /// Only the second branch touched it after they separated.
    OnlySecond,
    /// Both touched it and did the same things in the same order.
    Agree,
    /// Both touched it and did different things: a person has to look.
    Conflict,
}

/// What the two branches did to one object after they separated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ObjectChange {
    /// The stable identity of the object.
    pub object: String,
    /// How the branches stand on it.
    pub class: Class,
    /// The kinds of operation of the first branch on it, in order.
    pub first: Vec<String>,
    /// The kinds of operation of the second branch on it, in order.
    pub second: Vec<String>,
}

/// The comparison of two branches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BranchComparison {
    /// The name of the first branch.
    pub first: String,
    /// The name of the second branch.
    pub second: String,
    /// How many operations they share from the start.
    pub common: usize,
    /// How many operations only the first branch has after that.
    pub only_first: usize,
    /// How many operations only the second branch has after that.
    pub only_second: usize,
    /// The objects either branch touched after they separated, sorted by identity.
    pub objects: Vec<ObjectChange>,
    /// How many of the objects are in conflict.
    pub conflicts: usize,
}

/// What a branch did to one object: the kind and the value after of each operation, in order.
type Done = Vec<(String, Option<String>)>;

fn is_hash(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

impl Branches {
    /// Read the branches from JSON (a field that is not known is refused, and so is a branch written twice) and apply the size limits. Every operation must have
    /// a hash of 64 lower-case hexadecimal digits that no other operation of its branch has, a kind and an object.
    pub fn from_json(text: &str, config: &Config) -> Result<Branches, DexpError> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if !text.trim_start().starts_with('{') {
            return Err(DexpError::BadJson("a JSON object was expected".into()));
        }
        let parsed: Branches =
            serde_json::from_str(text).map_err(|e| DexpError::BadJson(e.to_string()))?;
        let total: usize = parsed.branches.values().map(Vec::len).sum();
        if total > config.max_branch_operations {
            return Err(DexpError::TooLarge {
                what: "branch operations",
            });
        }
        for (name, operations) in &parsed.branches {
            let mut seen = BTreeSet::new();
            for (place, op) in operations.iter().enumerate() {
                if !is_hash(&op.hash) {
                    return Err(DexpError::BadInput(format!(
                        "operation {} of the branch `{name}`: the hash is not 64 lower-case hexadecimal digits",
                        place + 1
                    )));
                }
                if op.kind.trim().is_empty() || op.object.trim().is_empty() {
                    return Err(DexpError::BadInput(format!(
                        "operation {} of the branch `{name}` has no kind or no object",
                        place + 1
                    )));
                }
                if !seen.insert(op.hash.as_str()) {
                    return Err(DexpError::BadInput(format!(
                        "the branch `{name}` holds the operation {} twice",
                        place + 1
                    )));
                }
            }
        }
        Ok(parsed)
    }

    /// Compare two branches by name.
    pub fn compare(&self, first: &str, second: &str) -> Result<BranchComparison, DexpError> {
        fn get<'a>(set: &'a Branches, name: &str) -> Result<&'a Vec<Operation>, DexpError> {
            set.branches
                .get(name)
                .ok_or_else(|| DexpError::BadInput(format!("there is no branch `{name}`")))
        }
        let (a, b) = (get(self, first)?, get(self, second)?);
        let common = a
            .iter()
            .zip(b)
            .take_while(|(x, y)| x.hash == y.hash)
            .count();
        let (tail_a, tail_b) = (&a[common..], &b[common..]);
        let group = |tail: &[Operation]| {
            let mut map: BTreeMap<String, Done> = BTreeMap::new();
            for op in tail {
                map.entry(op.object.clone())
                    .or_default()
                    .push((op.kind.clone(), op.after.clone()));
            }
            map
        };
        let (done_a, done_b) = (group(tail_a), group(tail_b));
        let objects: BTreeSet<&String> = done_a.keys().chain(done_b.keys()).collect();
        let mut out = Vec::new();
        let mut conflicts = 0;
        for object in objects {
            let (x, y) = (done_a.get(object), done_b.get(object));
            let class = match (x, y) {
                (Some(_), None) => Class::OnlyFirst,
                (None, Some(_)) => Class::OnlySecond,
                (Some(p), Some(q)) if p == q => Class::Agree,
                _ => Class::Conflict,
            };
            if class == Class::Conflict {
                conflicts += 1;
            }
            let kinds = |list: Option<&Done>| -> Vec<String> {
                list.map(|l| l.iter().map(|(k, _)| k.clone()).collect())
                    .unwrap_or_default()
            };
            out.push(ObjectChange {
                object: object.clone(),
                class,
                first: kinds(x),
                second: kinds(y),
            });
        }
        Ok(BranchComparison {
            first: first.to_string(),
            second: second.to_string(),
            common,
            only_first: tail_a.len(),
            only_second: tail_b.len(),
            objects: out,
            conflicts,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash(n: u64) -> String {
        format!("{n:064x}")
    }

    fn op(n: u64, kind: &str, object: &str, after: Option<&str>) -> Operation {
        Operation {
            hash: hash(n),
            kind: kind.to_string(),
            object: object.to_string(),
            after: after.map(str::to_string),
        }
    }

    fn branches(list: &[(&str, Vec<Operation>)]) -> Branches {
        Branches {
            branches: list
                .iter()
                .map(|(n, o)| (n.to_string(), o.clone()))
                .collect(),
        }
    }

    #[test]
    fn two_branches_that_are_the_same_have_nothing_to_look_at() {
        let ops = vec![op(1, "moved", "R1", Some("1")), op(2, "moved", "R2", None)];
        let b = branches(&[("main", ops.clone()), ("copy", ops)]);
        let c = b.compare("main", "copy").unwrap();
        assert_eq!(
            (c.common, c.only_first, c.only_second, c.conflicts),
            (2, 0, 0, 0)
        );
        assert!(c.objects.is_empty());
    }

    #[test]
    fn a_branch_that_is_ahead_has_only_its_own_objects() {
        let base = vec![op(1, "moved", "R1", Some("1"))];
        let mut ahead = base.clone();
        ahead.push(op(2, "moved", "C1", Some("5")));
        let b = branches(&[("main", base), ("work", ahead)]);
        let c = b.compare("main", "work").unwrap();
        assert_eq!((c.common, c.only_first, c.only_second), (1, 0, 1));
        assert_eq!(c.objects.len(), 1);
        assert_eq!(c.objects[0].class, Class::OnlySecond);
        assert_eq!(c.objects[0].second, vec!["moved"]);
        assert_eq!(c.conflicts, 0);
    }

    #[test]
    fn objects_touched_by_both_agree_or_clash() {
        let base = vec![op(1, "moved", "R1", Some("1"))];
        let mut a = base.clone();
        a.push(op(10, "set", "R2", Some("4")));
        a.push(op(11, "set", "R3", Some("7")));
        let mut b = base.clone();
        b.push(op(20, "set", "R2", Some("4")));
        b.push(op(21, "set", "R3", Some("8")));
        let b = branches(&[("a", a), ("b", b)]);
        let c = b.compare("a", "b").unwrap();
        let class = |o: &str| c.objects.iter().find(|x| x.object == o).unwrap().class;
        assert_eq!(class("R2"), Class::Agree);
        assert_eq!(class("R3"), Class::Conflict);
        assert_eq!(c.conflicts, 1);
        assert_eq!(c.common, 1);
    }

    #[test]
    fn a_different_order_of_the_same_operations_on_an_object_is_a_conflict() {
        let a = vec![
            op(10, "moved", "R1", Some("1")),
            op(11, "set", "R1", Some("2")),
        ];
        let b = vec![
            op(20, "set", "R1", Some("2")),
            op(21, "moved", "R1", Some("1")),
        ];
        let c = branches(&[("a", a), ("b", b)]).compare("a", "b").unwrap();
        assert_eq!((c.common, c.conflicts), (0, 1));
    }

    #[test]
    fn the_objects_come_sorted_and_the_common_part_is_only_from_the_start() {
        // the same hash later in the list does not count as common
        let a = vec![op(1, "x", "A", None), op(2, "x", "B", None)];
        let b = vec![op(9, "x", "Z", None), op(2, "x", "B", None)];
        let c = branches(&[("a", a), ("b", b)]).compare("a", "b").unwrap();
        assert_eq!(c.common, 0);
        let names: Vec<_> = c.objects.iter().map(|o| o.object.as_str()).collect();
        assert_eq!(names, vec!["A", "B", "Z"]);
        assert_eq!(c.objects[1].class, Class::Agree);
    }

    #[test]
    fn an_unknown_branch_is_an_error() {
        let b = branches(&[("main", vec![])]);
        assert!(matches!(
            b.compare("main", "nobody"),
            Err(DexpError::BadInput(_))
        ));
        assert!(matches!(
            b.compare("nobody", "main"),
            Err(DexpError::BadInput(_))
        ));
    }

    fn json(ops: &str) -> String {
        format!(r#"{{"branches":{{"main":[{ops}]}}}}"#)
    }

    fn one(n: u64) -> String {
        format!(r#"{{"hash":"{}","kind":"moved","object":"R1"}}"#, hash(n))
    }

    #[test]
    fn the_history_file_fields_that_are_not_used_are_ignored() {
        let text = format!(
            r#"{{"branches":{{"main":[{{"seq":1,"parent":"","kind":"moved","object":"R1","summary":"s","before":"a","after":"b","hash":"{}"}}]}}}}"#,
            hash(1)
        );
        let b = Branches::from_json(&text, &Config::default()).unwrap();
        assert_eq!(b.branches["main"][0].after.as_deref(), Some("b"));
        // and so is the byte order mark of an editor
        assert!(Branches::from_json(&format!("\u{feff}{text}"), &Config::default()).is_ok());
    }

    #[test]
    fn reading_refuses_what_would_make_the_comparison_meaningless() {
        let config = Config::default();
        let upper = hash(255).to_uppercase();
        let cases = [
            // a hash that is not 64 lower-case hexadecimal digits
            json(r#"{"hash":"abc","kind":"k","object":"o"}"#),
            json(&format!(r#"{{"hash":"{upper}","kind":"k","object":"o"}}"#)),
            json(&format!(
                r#"{{"hash":"{}z","kind":"k","object":"o"}}"#,
                &hash(1)[..63]
            )),
            // no object, no kind, blanks
            json(&format!(
                r#"{{"hash":"{}","kind":"k","object":""}}"#,
                hash(1)
            )),
            json(&format!(
                r#"{{"hash":"{}","kind":"  ","object":"o"}}"#,
                hash(1)
            )),
            // the same operation twice in a branch
            json(&format!("{},{}", one(1), one(1))),
            // a branch written twice
            r#"{"branches":{"a":[],"a":[]}}"#.to_string(),
            // a field the format does not know at the top
            r#"{"branches":{},"extra":1}"#.to_string(),
            // not an object
            "[]".to_string(),
            "".to_string(),
            "{".to_string(),
            r#"{"branches":[]}"#.to_string(),
        ];
        for text in cases {
            assert!(Branches::from_json(&text, &config).is_err(), "{text}");
        }
    }

    #[test]
    fn the_same_hash_in_two_branches_is_fine_and_the_size_limit_holds() {
        let text = format!(r#"{{"branches":{{"a":[{}],"b":[{}]}}}}"#, one(1), one(1));
        assert!(Branches::from_json(&text, &Config::default()).is_ok());
        let small = Config::parse("max_branch_operations = 1\n").unwrap();
        assert!(matches!(
            Branches::from_json(&text, &small),
            Err(DexpError::TooLarge { .. })
        ));
        let ok = format!(r#"{{"branches":{{"a":[{}]}}}}"#, one(1));
        assert!(Branches::from_json(&ok, &small).is_ok());
    }

    struct Seeded(u64);

    impl Seeded {
        fn below(&mut self, n: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % n
        }
    }

    fn random_branch(rng: &mut Seeded, base: &[Operation], salt: u64) -> Vec<Operation> {
        let mut out = base.to_vec();
        let kinds = ["moved", "set"];
        let objects = ["R1", "R2", "C1", "U3"];
        let afters = [None, Some("1"), Some("2")];
        for i in 0..rng.below(6) {
            out.push(op(
                1000 * salt + i,
                kinds[rng.below(2) as usize],
                objects[rng.below(4) as usize],
                afters[rng.below(3) as usize],
            ));
        }
        out
    }

    #[test]
    fn the_comparison_of_random_branches_mirrors_when_they_are_swapped() {
        let mut rng = Seeded(0xC0FF_EE12_3456_789B);
        for round in 0..300 {
            let base: Vec<Operation> = (0..rng.below(4))
                .map(|i| op(i + 1, "moved", "R9", None))
                .collect();
            let a = random_branch(&mut rng, &base, 1);
            let b = random_branch(&mut rng, &base, 2);
            let (la, lb) = (a.len(), b.len());
            let set = branches(&[("a", a), ("b", b)]);
            let ab = set.compare("a", "b").unwrap();
            let ba = set.compare("b", "a").unwrap();
            assert_eq!(ab.common, ba.common, "round {round}");
            assert!(ab.common >= base.len(), "round {round}");
            assert_eq!(ab.common + ab.only_first, la, "round {round}");
            assert_eq!(ab.common + ab.only_second, lb, "round {round}");
            assert_eq!(ab.only_first, ba.only_second, "round {round}");
            assert_eq!(ab.conflicts, ba.conflicts, "round {round}");
            assert_eq!(ab.objects.len(), ba.objects.len(), "round {round}");
            for (x, y) in ab.objects.iter().zip(&ba.objects) {
                assert_eq!(x.object, y.object, "round {round}");
                let mirrored = match x.class {
                    Class::OnlyFirst => Class::OnlySecond,
                    Class::OnlySecond => Class::OnlyFirst,
                    other => other,
                };
                assert_eq!(mirrored, y.class, "round {round}");
            }
            let same = set.compare("a", "a").unwrap();
            assert_eq!((same.only_first, same.conflicts), (0, 0), "round {round}");
        }
    }
}
