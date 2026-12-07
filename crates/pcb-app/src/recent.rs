use std::io;

use crate::config;

/// Maximum number of non-favorite patterns kept.
const LIMIT: usize = 10;
const USED_FILE: &str = "recent.txt";
const FAVORITES_FILE: &str = "favorites.txt";

/// Recently guarded patterns with favorites pinned on top, persisted one per line.
pub struct Recent {
    patterns: Patterns,
}

pub struct Entry<'a> {
    pub pattern: &'a str,
    pub is_favorite: bool,
}

impl Recent {
    pub fn load() -> Self {
        let mut patterns = Patterns {
            used: read_lines(USED_FILE),
            favorites: read_lines(FAVORITES_FILE),
        };
        patterns.prune();
        Self { patterns }
    }

    /// Favorites by pin time, then the rest by use time, most recent first.
    pub fn iter(&self) -> impl Iterator<Item = Entry<'_>> {
        self.patterns.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.patterns.used.is_empty() && self.patterns.favorites.is_empty()
    }

    pub fn push(&mut self, pattern: &str) -> io::Result<()> {
        self.patterns.push(pattern);
        self.save()
    }

    pub fn toggle_favorite(&mut self, pattern: &str) -> io::Result<()> {
        self.patterns.toggle_favorite(pattern);
        self.save()
    }

    pub fn remove(&mut self, pattern: &str) -> io::Result<()> {
        self.patterns.remove(pattern);
        self.save()
    }

    fn save(&self) -> io::Result<()> {
        config::write(USED_FILE, &self.patterns.used.join("\n"))?;
        config::write(FAVORITES_FILE, &self.patterns.favorites.join("\n"))
    }
}

fn read_lines(name: &str) -> Vec<String> {
    config::read(name).lines().map(str::to_owned).collect()
}

/// Both lists are most recent first; `used` keeps favorites so unpinning restores their place.
struct Patterns {
    used: Vec<String>,
    favorites: Vec<String>,
}

impl Patterns {
    fn iter(&self) -> impl Iterator<Item = Entry<'_>> {
        let favorites = self.favorites.iter().map(|pattern| Entry {
            pattern,
            is_favorite: true,
        });
        let others = self
            .used
            .iter()
            .filter(|pattern| !self.is_favorite(pattern))
            .map(|pattern| Entry {
                pattern,
                is_favorite: false,
            });
        favorites.chain(others)
    }

    fn is_favorite(&self, pattern: &str) -> bool {
        self.favorites.iter().any(|favorite| favorite == pattern)
    }

    fn push(&mut self, pattern: &str) {
        move_to_front(&mut self.used, pattern);
        self.prune();
    }

    fn toggle_favorite(&mut self, pattern: &str) {
        if self.is_favorite(pattern) {
            self.favorites.retain(|favorite| favorite != pattern);
        } else {
            move_to_front(&mut self.favorites, pattern);
        }
        self.prune();
    }

    fn remove(&mut self, pattern: &str) {
        self.used.retain(|used| used != pattern);
        self.favorites.retain(|favorite| favorite != pattern);
    }

    fn prune(&mut self) {
        let mut others = 0;
        let favorites = &self.favorites;
        self.used.retain(|pattern| {
            favorites.contains(pattern) || {
                others += 1;
                others <= LIMIT
            }
        });
    }
}

fn move_to_front(patterns: &mut Vec<String>, pattern: &str) {
    patterns.retain(|recent| recent != pattern);
    patterns.insert(0, pattern.to_owned());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn patterns(used: &[&str], favorites: &[&str]) -> Patterns {
        let owned = |list: &[&str]| list.iter().map(|&pattern| pattern.to_owned()).collect();
        Patterns {
            used: owned(used),
            favorites: owned(favorites),
        }
    }

    fn listed(patterns: &Patterns) -> Vec<(&str, bool)> {
        patterns
            .iter()
            .map(|entry| (entry.pattern, entry.is_favorite))
            .collect()
    }

    #[test]
    fn used_pattern_moves_first_without_duplicate() {
        let mut patterns = patterns(&["a", "b"], &[]);
        patterns.push("b");
        assert_eq!(listed(&patterns), [("b", false), ("a", false)]);
    }

    #[test]
    fn favorites_are_pinned_newest_first() {
        let mut patterns = patterns(&["a", "b", "c"], &[]);
        patterns.toggle_favorite("c");
        patterns.toggle_favorite("b");
        patterns.push("c");
        assert_eq!(listed(&patterns), [("b", true), ("c", true), ("a", false)]);
    }

    #[test]
    fn unpinned_favorite_returns_to_its_use_time() {
        let mut patterns = patterns(&["a", "b", "c"], &["b"]);
        patterns.toggle_favorite("b");
        assert_eq!(
            listed(&patterns),
            [("a", false), ("b", false), ("c", false)]
        );
    }

    #[test]
    fn removed_pattern_leaves_both_lists() {
        let mut patterns = patterns(&["a", "b"], &["b"]);
        patterns.remove("b");
        assert_eq!(listed(&patterns), [("a", false)]);
    }

    #[test]
    fn oldest_non_favorite_drops_past_limit() {
        let used: Vec<String> = (0..LIMIT).map(|i| i.to_string()).collect();
        let oldest = used.last().cloned().unwrap_or_default();
        let mut patterns = Patterns {
            used,
            favorites: vec![oldest.clone()],
        };
        patterns.push("new");
        patterns.push("newer");
        assert!(patterns.is_favorite(&oldest));
        assert_eq!(
            patterns.iter().filter(|entry| !entry.is_favorite).count(),
            LIMIT
        );
        assert!(!patterns.used.contains(&(LIMIT - 2).to_string()));
    }
}
