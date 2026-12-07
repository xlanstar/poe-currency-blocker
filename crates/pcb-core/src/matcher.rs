use std::fmt;
use std::mem;
use std::str::FromStr;

use regex::{Regex, RegexBuilder};

/// Decides whether a copied item text is the crafting target.
///
/// Parsed from the in-game search syntax, see `docs/pattern.md`.
#[derive(Debug)]
pub struct Matcher {
    source: String,
    terms: Vec<Term>,
}

impl Matcher {
    pub fn is_match(&self, item_text: &str) -> bool {
        self.terms.iter().all(|term| term.is_match(item_text))
    }
}

impl FromStr for Matcher {
    type Err = InvalidPattern;

    fn from_str(source: &str) -> Result<Self, Self::Err> {
        let terms = split_terms(source)
            .iter()
            .map(|term| term.parse())
            .collect::<Result<Vec<_>, _>>()?;
        if terms.is_empty() {
            return Err(InvalidPattern::Empty);
        }
        Ok(Self {
            source: source.to_owned(),
            terms,
        })
    }
}

impl fmt::Display for Matcher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.source)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum InvalidPattern {
    #[error("pattern is empty")]
    Empty,
    #[error(transparent)]
    Regex(#[from] regex::Error),
}

#[derive(Debug)]
struct Term {
    regex: Regex,
    negated: bool,
}

impl Term {
    fn is_match(&self, item_text: &str) -> bool {
        self.regex.is_match(item_text) != self.negated
    }
}

impl FromStr for Term {
    type Err = regex::Error;

    fn from_str(term: &str) -> Result<Self, Self::Err> {
        let (negated, pattern) = term
            .strip_prefix('!')
            .map_or((false, term), |pattern| (true, pattern));
        let regex = RegexBuilder::new(pattern).case_insensitive(true).build()?;
        Ok(Self { regex, negated })
    }
}

fn split_terms(source: &str) -> Vec<String> {
    let mut terms = Vec::new();
    let mut term = String::new();
    let mut quoted = false;
    for c in source.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !term.is_empty() {
                    terms.push(mem::take(&mut term));
                }
            }
            c => term.push(c),
        }
    }
    if !term.is_empty() {
        terms.push(term);
    }
    terms
}

#[cfg(test)]
mod tests {
    use super::*;

    const ITEM: &str =
        "物品種類: 戒指\n稀有度: 魔法\n放大的 珊瑚戒指 之山貓\n--------\n+18 to Dexterity";

    fn matches(pattern: &str) -> bool {
        pattern.parse::<Matcher>().unwrap().is_match(ITEM)
    }

    #[test]
    fn all_terms_must_match() {
        assert!(matches("放大的 山貓"));
        assert!(!matches("放大的 著迷的"));
    }

    #[test]
    fn alternation_within_term() {
        assert!(matches(r#""放大的|野蠻人的" "山貓|著迷的""#));
        assert!(!matches(
            r#""放大的|野蠻人的" "放大的|著迷的" "野蠻人的|著迷的""#
        ));
    }

    #[test]
    fn quotes_keep_spaces_in_term() {
        assert!(matches(r#""\+\d+ to Dexterity""#));
        assert!(!matches(r#""to Lynx""#));
    }

    #[test]
    fn bang_negates_term() {
        assert!(matches("!著迷的"));
        assert!(!matches(r#""!野蠻人的|放大的""#));
    }

    #[test]
    fn ignores_case() {
        assert!(matches("dexterity"));
    }

    #[test]
    fn invalid_regex_is_an_error() {
        assert!(matches!(
            "(".parse::<Matcher>(),
            Err(InvalidPattern::Regex(_))
        ));
    }

    #[test]
    fn blank_pattern_is_an_error() {
        assert!(matches!(
            r#" "" "#.parse::<Matcher>(),
            Err(InvalidPattern::Empty)
        ));
    }

    #[test]
    fn displays_original_pattern() {
        let source = r#""放大的|野蠻人的" 山貓"#;

        assert_eq!(source.parse::<Matcher>().unwrap().to_string(), source);
    }
}
