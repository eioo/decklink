//! Local title resolution over the verified Steam catalog.
//!
//! Exact and normalized keys are checked before any fuzzy ranking. Ambiguous
//! results stay ambiguous; there is no popularity tie-breaker.

use std::collections::{BTreeSet, HashMap};

use serde::Serialize;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use super::format::CatalogGame;

pub(crate) mod prepared;

const MAX_CANDIDATES: usize = 5;
const FUZZY_AUTO_SCORE: f64 = 0.92;
const FUZZY_REVIEW_SCORE: f64 = 0.75;
const FUZZY_MIN_SCORE: f64 = 0.45;
const FUZZY_AUTO_MARGIN: f64 = 0.05;
const FUZZY_AUTO_MIN_LENGTH: usize = 5;

const QUALIFIERS: &[&str] = &[
    "remastered",
    "remaster",
    "remake",
    "demo",
    "playtest",
    "soundtrack",
    "vr",
    "deluxe",
    "ultimate",
    "definitive",
    "complete",
    "edition",
    "prologue",
];

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamCandidate {
    pub app_id: u32,
    pub name: String,
    pub score: f64,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SteamResolution {
    Matched {
        candidate: SteamCandidate,
        method: String,
    },
    Ambiguous {
        candidates: Vec<SteamCandidate>,
    },
    NotFound {
        candidates: Vec<SteamCandidate>,
    },
    CatalogUnavailable,
}

macro_rules! entry_fields {
    ($( $field:ident : $type:ty ),* $(,)?) => {
        #[derive(Debug, Clone)]
        struct Entry {
            $( $field: $type, )*
        }

        /// Canonical field schema used by the prepared-catalog cache header.
        /// Generated from the same declaration as `Entry`; keep it that way.
        pub(crate) const ENTRY_SCHEMA: &[(&str, &str)] =
            &[ $( (stringify!($field), stringify!($type)), )* ];
    };
}

entry_fields! {
    app_id: u32,
    name: String,
    strict: String,
    compact: String,
    relaxed: String,
    relaxed_compact: String,
    digits: Vec<String>,
    qualifiers: BTreeSet<String>,
}

#[derive(Debug)]
pub struct CatalogIndex {
    games: Vec<CatalogGame>,
    entries: Vec<Entry>,
    app_ids: HashMap<u32, usize>,
    raw: HashMap<String, Vec<usize>>,
    strict: HashMap<String, Vec<usize>>,
    compact: HashMap<String, Vec<usize>>,
    relaxed_compact: HashMap<String, Vec<usize>>,
}

impl CatalogIndex {
    pub fn new(games: Vec<CatalogGame>) -> Self {
        let entries: Vec<Entry> = games.iter().map(entry).collect();
        let mut app_ids: HashMap<u32, usize> = HashMap::new();
        let mut raw: HashMap<String, Vec<usize>> = HashMap::new();
        let mut strict: HashMap<String, Vec<usize>> = HashMap::new();
        let mut compact: HashMap<String, Vec<usize>> = HashMap::new();
        let mut relaxed_compact: HashMap<String, Vec<usize>> = HashMap::new();

        for (index, entry) in entries.iter().enumerate() {
            // Keep the first occurrence, matching the old linear `find`.
            app_ids.entry(entry.app_id).or_insert(index);
            push_unique(&mut raw, games[index].name.trim().to_owned(), index);
            push_unique(&mut strict, entry.strict.clone(), index);
            push_unique(&mut compact, entry.compact.clone(), index);
            push_unique(&mut relaxed_compact, entry.relaxed_compact.clone(), index);
        }

        Self {
            games,
            entries,
            app_ids,
            raw,
            strict,
            compact,
            relaxed_compact,
        }
    }

    pub fn len(&self) -> usize {
        self.games.len()
    }

    pub fn is_empty(&self) -> bool {
        self.games.is_empty()
    }

    pub fn game(&self, app_id: u32) -> Option<&CatalogGame> {
        self.app_ids.get(&app_id).map(|index| &self.games[*index])
    }

    pub fn resolve(&self, title: &str) -> SteamResolution {
        let title = title.trim();
        if title.is_empty() {
            return SteamResolution::NotFound {
                candidates: Vec::new(),
            };
        }

        if let Some(indices) = self.raw.get(title) {
            return self.resolution_from_indices(indices, "exact", "Exact title");
        }

        let query = entry_from_title(title);
        if query.strict.is_empty() {
            return SteamResolution::NotFound {
                candidates: Vec::new(),
            };
        }

        if let Some(indices) = self.strict.get(&query.strict) {
            return self.resolution_from_indices(indices, "normalized", "Normalized title");
        }
        if let Some(indices) = self.compact.get(&query.compact) {
            return self.resolution_from_indices(indices, "compact", "Title without spaces");
        }
        if let Some(indices) = self.relaxed_compact.get(&query.relaxed_compact) {
            return self.resolution_from_indices(indices, "relaxed", "Relaxed title match");
        }

        if query.compact.chars().count() < 4 {
            return SteamResolution::NotFound {
                candidates: self.prefix_candidates(&query),
            };
        }

        self.fuzzy(&query)
    }

    fn resolution_from_indices(
        &self,
        indices: &[usize],
        method: &str,
        reason: &str,
    ) -> SteamResolution {
        if indices.len() == 1 {
            let entry = &self.entries[indices[0]];
            return SteamResolution::Matched {
                candidate: SteamCandidate {
                    app_id: entry.app_id,
                    name: entry.name.clone(),
                    score: 1.0,
                    reason: reason.to_owned(),
                },
                method: method.to_owned(),
            };
        }

        let mut candidates: Vec<SteamCandidate> = indices
            .iter()
            .take(MAX_CANDIDATES)
            .map(|index| {
                let entry = &self.entries[*index];
                SteamCandidate {
                    app_id: entry.app_id,
                    name: entry.name.clone(),
                    score: 1.0,
                    reason: reason.to_owned(),
                }
            })
            .collect();
        candidates.sort_by_key(|candidate| candidate.app_id);
        SteamResolution::Ambiguous { candidates }
    }

    fn prefix_candidates(&self, query: &Entry) -> Vec<SteamCandidate> {
        let mut candidates: Vec<SteamCandidate> = self
            .entries
            .iter()
            .filter(|entry| entry.compact.starts_with(&query.compact))
            .take(MAX_CANDIDATES)
            .map(|entry| SteamCandidate {
                app_id: entry.app_id,
                name: entry.name.clone(),
                score: 0.5,
                reason: "Starts with the same text".to_owned(),
            })
            .collect();
        candidates.sort_by(|left, right| {
            left.name
                .len()
                .cmp(&right.name.len())
                .then_with(|| left.app_id.cmp(&right.app_id))
        });
        candidates
    }

    fn fuzzy(&self, query: &Entry) -> SteamResolution {
        let query_length = query.compact.chars().count();
        let query_tokens: BTreeSet<&str> = query.relaxed.split_whitespace().collect();
        let mut scored: Vec<(f64, bool, usize)> = Vec::new();

        for (index, entry) in self.entries.iter().enumerate() {
            let length = entry.compact.chars().count();
            if length == 0 {
                continue;
            }
            let ratio = query_length as f64 / length as f64;
            if !(0.35..=2.8).contains(&ratio) {
                continue;
            }

            let edit = strsim::normalized_damerau_levenshtein(&query.compact, &entry.compact);
            let candidate_tokens: BTreeSet<&str> = entry.relaxed.split_whitespace().collect();
            let dice = dice(&query_tokens, &candidate_tokens);
            let conflict = query.digits != entry.digits || query.qualifiers != entry.qualifiers;
            let score = (0.90 * edit + 0.10 * dice) * if conflict { 0.75 } else { 1.0 };
            if score >= FUZZY_MIN_SCORE {
                scored.push((score, conflict, index));
            }
        }

        scored.sort_by(|left, right| {
            right.0.total_cmp(&left.0).then_with(|| {
                self.entries[left.2]
                    .app_id
                    .cmp(&self.entries[right.2].app_id)
            })
        });

        let candidates: Vec<SteamCandidate> = scored
            .iter()
            .take(MAX_CANDIDATES)
            .map(|(score, conflict, index)| {
                let entry = &self.entries[*index];
                SteamCandidate {
                    app_id: entry.app_id,
                    name: entry.name.clone(),
                    score: *score,
                    reason: if *conflict {
                        "Similar title with a different number or edition".to_owned()
                    } else {
                        "Closest title match".to_owned()
                    },
                }
            })
            .collect();

        let Some((best_score, best_conflict, best_index)) = scored.first().copied() else {
            return SteamResolution::NotFound {
                candidates: Vec::new(),
            };
        };
        let lead = scored
            .get(1)
            .map_or(1.0, |(second_score, _, _)| best_score - second_score);
        let auto = best_score >= FUZZY_AUTO_SCORE
            && lead >= FUZZY_AUTO_MARGIN
            && query_length >= FUZZY_AUTO_MIN_LENGTH
            && !best_conflict;

        if auto {
            let entry = &self.entries[best_index];
            return SteamResolution::Matched {
                candidate: SteamCandidate {
                    app_id: entry.app_id,
                    name: entry.name.clone(),
                    score: best_score,
                    reason: "Close fuzzy match".to_owned(),
                },
                method: "fuzzy".to_owned(),
            };
        }

        if best_score >= FUZZY_REVIEW_SCORE {
            SteamResolution::Ambiguous { candidates }
        } else {
            SteamResolution::NotFound { candidates }
        }
    }
}

fn entry(game: &CatalogGame) -> Entry {
    let strict = strict_key(&game.name);
    Entry {
        app_id: game.app_id,
        name: game.name.clone(),
        compact: compact_key(&strict),
        relaxed: relaxed_key(&game.name),
        relaxed_compact: compact_key(&relaxed_key(&game.name)),
        digits: digit_runs(&strict),
        qualifiers: qualifier_tokens(&strict),
        strict,
    }
}

fn entry_from_title(title: &str) -> Entry {
    let strict = strict_key(title);
    Entry {
        app_id: 0,
        name: title.to_owned(),
        compact: compact_key(&strict),
        relaxed: relaxed_key(title),
        relaxed_compact: compact_key(&relaxed_key(title)),
        digits: digit_runs(&strict),
        qualifiers: qualifier_tokens(&strict),
        strict,
    }
}

fn push_unique(map: &mut HashMap<String, Vec<usize>>, key: String, index: usize) {
    if key.is_empty() {
        return;
    }
    map.entry(key).or_default().push(index);
}

pub fn strict_key(value: &str) -> String {
    let clean: String = value
        .chars()
        .filter(|character| !matches!(character, '™' | '®' | '©'))
        .collect();
    let folded: String = clean.nfkc().flat_map(char::to_lowercase).collect();
    let mut output = String::new();
    for character in folded.chars() {
        match character {
            '\'' | '’' | '‘' => {}
            character if character.is_alphanumeric() || is_combining_mark(character) => {
                output.push(character);
            }
            _ => output.push(' '),
        }
    }
    output.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn relaxed_key(value: &str) -> String {
    let expanded = value.replace('&', " and ");
    let strict = strict_key(&expanded);
    let romanized = strict
        .split_whitespace()
        .map(roman_token)
        .collect::<Vec<_>>()
        .join(" ");
    romanized
        .nfd()
        .filter(|character| !is_combining_mark(*character))
        .collect()
}

fn compact_key(value: &str) -> String {
    value
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect()
}

fn roman_token(token: &str) -> &str {
    match token {
        "i" => "1",
        "ii" => "2",
        "iii" => "3",
        "iv" => "4",
        "v" => "5",
        "vi" => "6",
        "vii" => "7",
        "viii" => "8",
        "ix" => "9",
        "x" => "10",
        _ => token,
    }
}

fn digit_runs(value: &str) -> Vec<String> {
    let mut runs = Vec::new();
    let mut run = String::new();
    for character in value.chars().chain(std::iter::once(' ')) {
        if character.is_ascii_digit() {
            run.push(character);
        } else if !run.is_empty() {
            runs.push(std::mem::take(&mut run));
        }
    }
    runs
}

fn qualifier_tokens(value: &str) -> BTreeSet<String> {
    value
        .split_whitespace()
        .filter(|token| QUALIFIERS.contains(token))
        .map(str::to_owned)
        .collect()
}

fn dice(left: &BTreeSet<&str>, right: &BTreeSet<&str>) -> f64 {
    if left.is_empty() || right.is_empty() {
        return 0.0;
    }
    2.0 * left.intersection(right).count() as f64 / (left.len() + right.len()) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> CatalogIndex {
        CatalogIndex::new(vec![
            CatalogGame {
                app_id: 10,
                name: "Ember-Ridge".to_owned(),
            },
            CatalogGame {
                app_id: 220,
                name: "Star-Drift 2".to_owned(),
            },
            CatalogGame {
                app_id: 400,
                name: "Portal".to_owned(),
            },
            CatalogGame {
                app_id: 620,
                name: "Cairn 2".to_owned(),
            },
            CatalogGame {
                app_id: 730,
                name: "Ember-Ridge 2".to_owned(),
            },
            CatalogGame {
                app_id: 292030,
                name: "The Keeper 3: Ash Trail".to_owned(),
            },
            CatalogGame {
                app_id: 1086940,
                name: "Ashur's Gate 3".to_owned(),
            },
            CatalogGame {
                app_id: 1091500,
                name: "Neonforge 2077".to_owned(),
            },
            CatalogGame {
                app_id: 1245620,
                name: "ORBITAL ORCHARD™".to_owned(),
            },
            CatalogGame {
                app_id: 900001,
                name: "Same Title".to_owned(),
            },
            CatalogGame {
                app_id: 900002,
                name: "Same Title".to_owned(),
            },
        ])
    }

    fn matched(resolution: SteamResolution) -> (u32, String) {
        match resolution {
            SteamResolution::Matched { candidate, method } => (candidate.app_id, method),
            other => panic!("expected matched, got {other:?}"),
        }
    }

    #[test]
    fn looks_up_games_by_app_id_without_scanning() {
        let index = fixture();
        assert_eq!(
            index.game(1245620).map(|game| game.name.as_str()),
            Some("ORBITAL ORCHARD™")
        );
        assert!(index.game(999_999).is_none());
    }

    #[test]
    fn keeps_the_first_game_for_duplicate_app_ids() {
        let index = CatalogIndex::new(vec![
            CatalogGame {
                app_id: 42,
                name: "First".to_owned(),
            },
            CatalogGame {
                app_id: 42,
                name: "Second".to_owned(),
            },
        ]);

        assert_eq!(index.game(42).map(|game| game.name.as_str()), Some("First"));
        assert_eq!(index.len(), 2);
    }

    #[test]
    fn resolves_exact_and_normalized_titles() {
        let index = fixture();
        assert_eq!(
            matched(index.resolve("Ember-Ridge")),
            (10, "exact".to_owned())
        );
        assert_eq!(
            matched(index.resolve("counter strike 2")),
            (730, "normalized".to_owned())
        );
        assert_eq!(
            matched(index.resolve("THE KEEPER 3 ASH TRAIL")),
            (292030, "normalized".to_owned())
        );
        assert_eq!(
            matched(index.resolve("Neonforge2077")),
            (1091500, "compact".to_owned())
        );
        assert_eq!(
            matched(index.resolve("Ashurs Gate III")),
            (1086940, "relaxed".to_owned())
        );
        assert_eq!(
            matched(index.resolve("ORBITAL ORCHARD™")),
            (1245620, "exact".to_owned())
        );
    }

    #[test]
    fn keeps_duplicate_titles_ambiguous() {
        assert!(matches!(
            fixture().resolve("Same Title"),
            SteamResolution::Ambiguous { candidates } if candidates.len() == 2
        ));
    }

    #[test]
    fn never_collapses_sequels_or_editions() {
        assert_eq!(
            matched(fixture().resolve("Portal")),
            (400, "exact".to_owned())
        );
        assert!(matches!(
            fixture().resolve("Cairn 3"),
            SteamResolution::NotFound { .. } | SteamResolution::Ambiguous { .. }
        ));
    }

    #[test]
    fn suggests_but_does_not_auto_accept_a_typo() {
        let resolution = fixture().resolve("Star Dirft 2");
        match resolution {
            SteamResolution::Ambiguous { candidates }
            | SteamResolution::NotFound { candidates } => {
                assert_eq!(candidates[0].app_id, 220);
            }
            SteamResolution::Matched { candidate, .. } => panic!("auto-matched {candidate:?}"),
            SteamResolution::CatalogUnavailable => panic!("unexpected unavailable"),
        }
    }

    #[test]
    fn short_queries_only_return_prefix_suggestions() {
        assert!(matches!(
            fixture().resolve("por"),
            SteamResolution::NotFound { candidates } if !candidates.is_empty()
        ));
    }
}
