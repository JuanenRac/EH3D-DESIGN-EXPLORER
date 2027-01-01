// =============================================================================
// EH3D-DESIGN-EXPLORER - src/report.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The comparison written as a document a person can read: the criteria, every alternative with its figures and its place, the tools the figures come from and
//! the findings of the check. It is written in any of the eight languages of the suite; the names, the values and the messages of the findings stay as they are.
//! It names no best alternative and reads no clock: the same study gives the same text.

use crate::config::Config;
use crate::explore::{Goal, Study};
use eh3d_cli_kit::text::one_line;
use eh3d_i18n::{fill, Lang, COUNT};
use std::collections::BTreeSet;

type Text = [&'static str; COUNT];

const TITLE: Text = [
    "Comparison of alternatives",
    "Comparación de alternativas",
    "Vergleich der Alternativen",
    "Comparaison des variantes",
    "Confronto delle alternative",
    "代替案の比較",
    "备选方案比较",
    "Comparação de alternativas",
];
const CRITERIA: Text = [
    "Criteria",
    "Criterios",
    "Kriterien",
    "Critères",
    "Criteri",
    "評価基準",
    "评价标准",
    "Critérios",
];
const LOWER: Text = [
    "{0}: lower is better",
    "{0}: cuanto menor, mejor",
    "{0}: kleiner ist besser",
    "{0} : plus petit est meilleur",
    "{0}: più basso è meglio",
    "{0}: 小さいほど良い",
    "{0}：越小越好",
    "{0}: quanto menor, melhor",
];
const HIGHER: Text = [
    "{0}: higher is better",
    "{0}: cuanto mayor, mejor",
    "{0}: größer ist besser",
    "{0} : plus grand est meilleur",
    "{0}: più alto è meglio",
    "{0}: 大きいほど良い",
    "{0}：越大越好",
    "{0}: quanto maior, melhor",
];
const EQUAL_WITHIN: Text = [
    "Figures that differ by no more than {0} of the larger one count as equal.",
    "Las cifras que difieren en no más de {0} de la mayor cuentan como iguales.",
    "Zahlen, die sich um höchstens {0} der größeren unterscheiden, gelten als gleich.",
    "Les chiffres qui diffèrent d'au plus {0} du plus grand comptent comme égaux.",
    "Le cifre che differiscono di non più di {0} della maggiore contano come uguali.",
    "差が大きい方の値の {0} 以内の数値は同じとみなします。",
    "相差不超过较大值的 {0} 的数值视为相等。",
    "Os valores que diferem em não mais de {0} do maior contam como iguais.",
];
const ALTERNATIVES: Text = [
    "Alternatives",
    "Alternativas",
    "Alternativen",
    "Variantes",
    "Alternative",
    "代替案",
    "备选方案",
    "Alternativas em análise",
];
const NAME: Text = [
    "Name",
    "Nombre",
    "Name der Alternative",
    "Nom",
    "Nome",
    "名前",
    "名称",
    "Nome da alternativa",
];
const PLACE: Text = [
    "Place",
    "Situación",
    "Stellung",
    "Position",
    "Posizione",
    "位置づけ",
    "地位",
    "Posição",
];
const NON_DOMINATED: Text = [
    "non-dominated",
    "no dominada",
    "nicht dominiert",
    "non dominée",
    "non dominata",
    "非劣",
    "非劣解",
    "não dominada",
];
const DOMINATED: Text = [
    "dominated by {0}",
    "dominada por {0}",
    "dominiert von {0}",
    "dominée par {0}",
    "dominata da {0}",
    "{0} に劣る",
    "被 {0} 支配",
    "dominada por {0}",
];
const INCOMPLETE: Text = [
    "incomplete, not compared",
    "incompleta, sin comparar",
    "unvollständig, nicht verglichen",
    "incomplète, non comparée",
    "incompleta, non confrontata",
    "不完全のため比較していません",
    "不完整，未参与比较",
    "incompleta, não comparada",
];
const SOURCES: Text = [
    "Tools the figures come from",
    "Herramientas de las que proceden las cifras",
    "Werkzeuge, von denen die Zahlen stammen",
    "Outils dont proviennent les chiffres",
    "Strumenti da cui vengono le cifre",
    "数値の出所となるツール",
    "数据来源工具",
    "Ferramentas de onde vêm os valores",
];
const FINDINGS: Text = [
    "Findings of the check",
    "Hallazgos de la comprobación",
    "Befunde der Prüfung",
    "Constats de la vérification",
    "Rilievi del controllo",
    "チェックの指摘",
    "检查发现项",
    "Constatações da verificação",
];
const NONE: Text = [
    "None.",
    "Ninguno.",
    "Keine.",
    "Aucun.",
    "Nessuno.",
    "ありません。",
    "无。",
    "Nenhum.",
];
const NO_BEST: Text = [
    "No alternative is named as the best one: the choice belongs to the person who decides.",
    "No se señala ninguna alternativa como la mejor: la elección es de quien decide.",
    "Keine Alternative wird als die beste benannt: die Wahl trifft, wer entscheidet.",
    "Aucune variante n'est désignée comme la meilleure : le choix revient à la personne qui décide.",
    "Nessuna alternativa è indicata come la migliore: la scelta spetta a chi decide.",
    "どの代替案も最良とは示しません。選ぶのは決定する人です。",
    "不会指定任何方案为最佳：选择由决策者做出。",
    "Nenhuma alternativa é indicada como a melhor: a escolha é de quem decide.",
];

#[cfg(test)]
const ALL_TEXTS: &[Text] = &[
    TITLE,
    CRITERIA,
    LOWER,
    HIGHER,
    EQUAL_WITHIN,
    ALTERNATIVES,
    NAME,
    PLACE,
    NON_DOMINATED,
    DOMINATED,
    INCOMPLETE,
    SOURCES,
    FINDINGS,
    NONE,
    NO_BEST,
];

/// A text of the study put in a cell of a table: one line, with the characters that separate cells escaped.
fn cell(text: &str) -> String {
    one_line(text).replace('\\', "\\\\").replace('|', "\\|")
}

/// The document of the comparison of `study` in `lang`.
pub fn render(study: &Study, config: &Config, lang: Lang) -> String {
    let say = |text: &Text| lang.pick(text).to_string();
    let mut out = vec![format!("# {}", say(&TITLE)), String::new()];
    out.push(format!("## {}", say(&CRITERIA)));
    out.push(String::new());
    for (name, goal) in &study.criteria {
        let text = match goal {
            Goal::Min => &LOWER,
            Goal::Max => &HIGHER,
        };
        out.push(format!("- {}", fill(lang.pick(text), &[&one_line(name)])));
    }
    out.push(String::new());
    // the tolerance changes which alternatives are on the front, so the report says it
    if config.equal_within > 0.0 {
        let within = config.equal_within.to_string();
        out.push(fill(lang.pick(&EQUAL_WITHIN), &[&within]));
        out.push(String::new());
    }
    out.push(format!("## {}", say(&ALTERNATIVES)));
    out.push(String::new());
    let mut header = vec![say(&NAME)];
    header.extend(study.criteria.keys().map(|k| cell(k)));
    header.push(say(&PLACE));
    out.push(format!("| {} |", header.join(" | ")));
    out.push(format!("|{}", "---|".repeat(header.len())));
    // the order of the placements (by name, the same sort), so that two of the same name keep their own figures
    let mut ordered: Vec<_> = study.candidates.iter().collect();
    ordered.sort_by(|a, b| a.name.cmp(&b.name));
    for (candidate, place) in ordered.into_iter().zip(study.placements(config)) {
        let mut row = vec![cell(&place.name)];
        for criterion in study.criteria.keys() {
            row.push(
                candidate
                    .metrics
                    .get(criterion)
                    .map_or_else(|| "-".to_string(), |m| m.value.to_string()),
            );
        }
        row.push(if place.incomplete {
            say(&INCOMPLETE)
        } else if place.non_dominated {
            say(&NON_DOMINATED)
        } else {
            fill(
                lang.pick(&DOMINATED),
                &[&cell(&place.dominated_by.join(", "))],
            )
        });
        out.push(format!("| {} |", row.join(" | ")));
    }
    out.push(String::new());
    out.push(say(&NO_BEST));
    out.push(String::new());
    out.push(format!("## {}", say(&SOURCES)));
    out.push(String::new());
    let sources: BTreeSet<String> = study
        .candidates
        .iter()
        .flat_map(|c| c.metrics.values())
        .map(|m| one_line(&m.source).trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if sources.is_empty() {
        out.push(say(&NONE));
    } else {
        out.extend(sources.iter().map(|s| format!("- {s}")));
    }
    out.push(String::new());
    out.push(format!("## {}", say(&FINDINGS)));
    out.push(String::new());
    let findings = study.check();
    if findings.is_empty() {
        out.push(say(&NONE));
    }
    for f in &findings {
        let line = format!("{} [{}]: {}", f.code.as_str(), f.subject, f.message);
        out.push(format!("- {}", one_line(&line)));
    }
    let mut text = out.join("\n");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const STUDY: &str = r#"{"criteria":{"cost_eur":"min","margin_pct":"max"},"candidates":[
      {"name":"a","metrics":{"cost_eur":{"value":1,"source":"t 1"},"margin_pct":{"value":9,"source":"t 2"}}},
      {"name":"b","metrics":{"cost_eur":{"value":2,"source":"t 1"},"margin_pct":{"value":5,"source":"t 2"}}},
      {"name":"c|d","metrics":{"cost_eur":{"value":2,"source":"t 1"}}}]}"#;

    fn study() -> Study {
        Study::from_json(STUDY, &Config::default()).unwrap()
    }

    #[test]
    fn two_alternatives_of_the_same_name_each_show_their_own_figures() {
        let text = r#"{"criteria":{"cost_eur":"min"},"candidates":[
          {"name":"A","metrics":{"cost_eur":{"value":11,"source":"t 1"}}},
          {"name":"A","metrics":{"cost_eur":{"value":22,"source":"t 1"}}}]}"#;
        let study = Study::from_json(text, &Config::default()).unwrap();
        let table = render(&study, &Config::default(), Lang::En);
        assert!(table.contains("| A | 11 |"), "{table}");
        assert!(table.contains("| A | 22 |"), "{table}");
    }

    #[test]
    fn the_report_says_the_tolerance_of_equal_figures() {
        let exact = render(&study(), &Config::default(), Lang::En);
        assert!(!exact.contains("count as equal"), "{exact}");
        let config = Config {
            equal_within: 0.125,
            ..Config::default()
        };
        let text = render(&study(), &config, Lang::En);
        assert!(text.contains("no more than 0.125 of the larger"), "{text}");
    }

    #[test]
    fn the_report_shows_every_alternative_and_names_no_best_one() {
        let text = render(&study(), &Config::default(), Lang::En);
        assert!(
            text.contains("| Name | cost_eur | margin_pct | Place |"),
            "{text}"
        );
        assert!(text.contains("| a | 1 | 9 | non-dominated |"), "{text}");
        assert!(text.contains("| b | 2 | 5 | dominated by a |"), "{text}");
        assert!(
            text.contains("| c\\|d | 2 | - | incomplete, not compared |"),
            "{text}"
        );
        assert!(text.contains("- margin_pct: higher is better"));
        assert!(text.contains("- t 1\n- t 2\n"), "{text}");
        assert!(text.contains("PHOENIX-DEXP-002"), "{text}");
        assert!(text.contains("No alternative is named as the best one"));
    }

    #[test]
    fn the_report_is_written_in_every_language_with_the_same_figures() {
        assert_eq!(eh3d_i18n::check_table(ALL_TEXTS), Ok(()));
        let mut seen = BTreeSet::new();
        for lang in Lang::ALL {
            let text = render(&study(), &Config::default(), lang);
            assert!(text.contains("PHOENIX-DEXP-002"), "{text}");
            seen.insert(text);
        }
        assert_eq!(seen.len(), 8);
        assert!(render(&study(), &Config::default(), Lang::Pt).contains("quanto menor, melhor"));
    }
}
