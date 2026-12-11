//! Named folds for discovery titles and names.
//!
//! Discovery uses three deliberately different text policies. Keeping them
//! separately named makes it explicit which comparison a call site needs:
//!
//! - [`strip_title_decorations`] cleans a raw folder or file name into a
//!   human-readable title.
//! - [`fold_title`] reduces a raw title or name to lower-case letters and
//!   digits, but does not understand version decoration.
//! - [`fold_title_without_decorations`] combines both: it strips decoration,
//!   then folds, so a noisy executable stem can be compared with a cleaned
//!   display title.
//!
//! Duplicate identity is a different policy. [`crate::steam::identity`] owns
//! `executable_key`, `title_key` and `unquote_executable`; those keys preserve
//! punctuation and path shape for equality. Do not replace them with these
//! folds or route discovery heuristics through them.

/// Removes version, build, platform and distribution decoration from a title.
///
/// The value is split on whitespace and on the separators `.`, `_`, `(`,
/// `)`, `[`, `]` and `~`. Tokens are kept until the first marker:
///
/// - `v` followed by an ASCII digit (`v1`, `v5.0.1`, `v127a`);
/// - `build`;
/// - `win64`, `win32`, `linux64`, `linux32`, `public`, `csf`, `portable`;
/// - `b` followed by at least six ASCII digits (`B21547055`).
///
/// The first marker and everything after it are dropped. Kept tokens are
/// rejoined with single spaces. Case and punctuation inside a kept token are
/// preserved, so the result is a display title, not a comparison key. If every
/// token is a marker, the original value is returned so a title never becomes
/// empty.
pub fn strip_title_decorations(value: &str) -> String {
    let tokens: Vec<&str> = without_packaging_suffix(value)
        .split(|character: char| {
            character.is_whitespace()
                || matches!(character, '.' | '_' | '(' | ')' | '[' | ']' | '~')
        })
        .filter(|token| !token.is_empty())
        .collect();

    let mut kept = Vec::new();
    for token in &tokens {
        let lower = token.to_ascii_lowercase();
        let marker = lower.starts_with('v')
            && lower
                .chars()
                .nth(1)
                .is_some_and(|character| character.is_ascii_digit())
            || lower == "build"
            || matches!(
                lower.as_str(),
                "win64" | "win32" | "linux64" | "linux32" | "public" | "csf" | "portable"
            )
            || (lower.starts_with('b')
                && lower.chars().skip(1).filter(char::is_ascii_digit).count() >= 6);
        if marker {
            break;
        }
        kept.push(*token);
    }

    let joined = if kept.is_empty() {
        value.to_owned()
    } else {
        kept.join(" ")
    };
    joined.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Recognize an explicit packaging label, not a publisher or group name.
fn without_packaging_suffix(value: &str) -> &str {
    let trimmed = value.trim_end();
    let suffix = trimmed
        .strip_suffix(']')
        .and_then(|text| text.rsplit_once('['))
        .or_else(|| {
            trimmed
                .strip_suffix(')')
                .and_then(|text| text.rsplit_once('('))
        })
        .or_else(|| trimmed.rsplit_once(" - "));
    if let Some((title, label)) = suffix
        && !title.trim().is_empty()
        && label
            .split(|c: char| !c.is_ascii_alphanumeric())
            .any(|word| word.eq_ignore_ascii_case("repack") || word.eq_ignore_ascii_case("repacks"))
    {
        return title.trim_end();
    }
    value
}

/// Loose comparison key for a title or name.
///
/// Keeps only Unicode alphanumeric characters, lower-cased with
/// [`char::to_lowercase`], and drops everything that is not a letter or digit:
/// whitespace, punctuation, separators and the dots in a version string. It
/// does *not* remove version tokens, so `"Aster v1.0"` folds to `"asterv102"`,
/// not `"aster"`.
///
/// Use this when both sides are raw names of the same kind, for example a
/// folder name against another folder name, or a generic directory name
/// against the known generic-directory list. Use
/// [`fold_title_without_decorations`] when one side may still carry a version
/// or build suffix.
pub fn fold_title(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Loose comparison key for a noisy title: strip decoration, then fold.
///
/// This is exactly [`fold_title`] applied to [`strip_title_decorations`]. It is
/// the fold for comparing an executable stem or folder name with a display
/// title, because either side may still end in a version, build or platform
/// token. It still drops all punctuation and separators.
pub fn fold_title_without_decorations(value: &str) -> String {
    fold_title(&strip_title_decorations(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_title_decorations_table() {
        let cases = [
            ("Aster", "Aster"),
            ("Aster v1.0.2", "Aster"),
            ("Quartz.Relay.v5.0.1.Archive(1)", "Quartz Relay"),
            ("Quartz Relay [Sample Group-Repack]", "Quartz Relay"),
            ("Quartz Relay (RePack by Sample Group)", "Quartz Relay"),
            ("Quartz Relay - Sample Group Repacks", "Quartz Relay"),
            ("Repack the Moon", "Repack the Moon"),
            ("Rune Prophet", "Rune Prophet"),
            ("Quartz Relay [Sample Group]", "Quartz Relay Sample Group"),
            (
                "Beacon.Yard.2.Paradise.v127a.Build.24203915-CSF",
                "Beacon Yard 2 Paradise",
            ),
            (
                "Beacon.Yard.Idle.Build.20253672.Win64.public",
                "Beacon Yard Idle",
            ),
            ("NARO B21547055~AG", "NARO"),
            ("Velvet Comet: Echoes!", "Velvet Comet: Echoes!"),
            ("Zip-Zip_Grove/2", "Zip-Zip Grove/2"),
            ("ÜNÏCODE Quest", "ÜNÏCODE Quest"),
            ("  Aster\tII\n", "Aster II"),
        ];
        for (input, expected) in cases {
            assert_eq!(strip_title_decorations(input), expected, "{input:?}");
        }
    }

    #[test]
    fn fold_title_table() {
        let cases = [
            ("Aster", "aster"),
            ("Aster v1.0.2", "asterv102"),
            ("Velvet Comet: Echoes!", "velvetcometechoes"),
            ("Zip-Zip_Grove/2", "zipzipgrove2"),
            ("ÜNÏCODE Quest", "ünïcodequest"),
            ("  Aster\tII\n", "asterii"),
        ];
        for (input, expected) in cases {
            assert_eq!(fold_title(input), expected, "{input:?}");
        }
    }

    #[test]
    fn fold_title_without_decorations_table() {
        let cases = [
            ("Aster", "aster"),
            ("Aster v1.0.2", "aster"),
            ("Quartz Relay [Sample Group Repack]", "quartzrelay"),
            ("Velvet Comet: Echoes!", "velvetcometechoes"),
            ("Zip-Zip_Grove/2", "zipzipgrove2"),
            ("ÜNÏCODE Quest", "ünïcodequest"),
            ("  Aster\tII\n", "asterii"),
        ];
        for (input, expected) in cases {
            assert_eq!(fold_title_without_decorations(input), expected, "{input:?}");
        }
    }

    #[test]
    fn decoration_fold_differs_from_plain_title_fold() {
        let decorated = "Quartz.Relay.v5.0.1.Archive";
        assert_eq!(fold_title(decorated), "quartzrelayv501archive");
        assert_eq!(fold_title_without_decorations(decorated), "quartzrelay");
        assert_ne!(
            fold_title(decorated),
            fold_title_without_decorations(decorated)
        );

        assert_eq!(
            fold_title_without_decorations(decorated),
            fold_title(&strip_title_decorations(decorated))
        );
    }

    #[test]
    fn marker_only_title_keeps_the_original_value() {
        assert_eq!(strip_title_decorations("v1.0.2"), "v1.0.2");
        assert_eq!(fold_title_without_decorations("v1.0.2"), "v102");
    }
}
