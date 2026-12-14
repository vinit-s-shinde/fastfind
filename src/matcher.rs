use memchr::memmem;
use regex::{Regex, RegexBuilder};

/// The matching engine selected by the CLI flags.
#[derive(Debug)]
pub enum Matcher {
    Regex(Regex),
    Literal(Box<LiteralMatcher>),
}

impl Matcher {
    pub fn is_match(&self, haystack: &str) -> bool {
        match self {
            Matcher::Regex(regex) => regex.is_match(haystack),
            Matcher::Literal(literal) => literal.is_match(haystack),
        }
    }
}

/// A fixed-string matcher. Case-sensitive searches use memchr's SIMD-backed
/// substring finder; ASCII case-insensitive searches compare candidate windows.
#[derive(Debug)]
pub struct LiteralMatcher {
    needle: Vec<u8>,
    finder: memmem::Finder<'static>,
    ignore_case: bool,
    ascii: bool,
    lower_needle: String,
}

impl LiteralMatcher {
    fn new(needle: &str, ignore_case: bool) -> Self {
        LiteralMatcher {
            needle: needle.as_bytes().to_vec(),
            finder: memmem::Finder::new(needle).into_owned(),
            ignore_case,
            ascii: needle.is_ascii(),
            lower_needle: needle.to_lowercase(),
        }
    }

    fn is_match(&self, haystack: &str) -> bool {
        if self.needle.is_empty() {
            return true;
        }
        if !self.ignore_case {
            return self.finder.find(haystack.as_bytes()).is_some();
        }
        if self.ascii {
            find_ascii_ignore_case(haystack.as_bytes(), &self.needle)
        } else {
            haystack.to_lowercase().contains(&self.lower_needle)
        }
    }
}

fn find_ascii_ignore_case(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    if needle.len() > haystack.len() {
        return false;
    }

    let first = needle[0];
    let lower = first.to_ascii_lowercase();
    let upper = first.to_ascii_uppercase();
    let mut offset = 0;

    while offset + needle.len() <= haystack.len() {
        let found = if lower == upper {
            memchr::memchr(lower, &haystack[offset..])
        } else {
            memchr::memchr2(lower, upper, &haystack[offset..])
        };
        let Some(pos) = found else {
            return false;
        };
        let start = offset + pos;
        let end = start + needle.len();
        if end > haystack.len() {
            return false;
        }
        if haystack[start..end].eq_ignore_ascii_case(needle) {
            return true;
        }
        offset = start + 1;
    }
    false
}

pub fn build_matcher(
    pattern: &str,
    fixed_strings: bool,
    ignore_case: bool,
) -> Result<Matcher, regex::Error> {
    if fixed_strings {
        Ok(Matcher::Literal(Box::new(LiteralMatcher::new(
            pattern,
            ignore_case,
        ))))
    } else {
        RegexBuilder::new(pattern)
            .case_insensitive(ignore_case)
            .build()
            .map(Matcher::Regex)
    }
}

/// Smart-case: search case-insensitively when the pattern has no uppercase
/// literals, case-sensitively otherwise. `--ignore-case` and
/// `--case-sensitive` explicitly override the heuristic.
pub fn wants_case_insensitive(
    pattern: &str,
    fixed_strings: bool,
    ignore_case: bool,
    case_sensitive: bool,
) -> bool {
    if ignore_case {
        true
    } else if case_sensitive {
        false
    } else {
        !has_uppercase_literal(pattern, fixed_strings)
    }
}

fn has_uppercase_literal(pattern: &str, fixed_strings: bool) -> bool {
    if fixed_strings {
        return pattern.chars().any(char::is_uppercase);
    }

    let mut chars = pattern.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            // Skip escaped characters so constructs like `\S` don't trigger
            // case-sensitive searching.
            let _ = chars.next();
            continue;
        }
        if ch.is_uppercase() {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smart_case_detects_uppercase_literals() {
        assert!(!has_uppercase_literal("needle", false));
        assert!(has_uppercase_literal("Needle", false));
        assert!(!has_uppercase_literal(r"\Sneedle", false));
        assert!(has_uppercase_literal(r"\\Sneedle", false));
        assert!(has_uppercase_literal(r"\Sneedle", true));
    }

    #[test]
    fn case_mode_overrides() {
        assert!(!wants_case_insensitive("Needle", false, false, false));
        assert!(wants_case_insensitive("Needle", false, true, false));
        assert!(!wants_case_insensitive("needle", false, false, true));
        assert!(wants_case_insensitive("needle", false, false, false));
        assert!(!wants_case_insensitive("NEEDLE", true, false, false));
    }

    #[test]
    fn literal_matcher_ignores_regex_metacharacters() {
        let matcher = LiteralMatcher::new("a.b(c)", false);
        assert!(matcher.is_match("prefix a.b(c) suffix"));
        assert!(!matcher.is_match("prefix axb(c) suffix"));
    }

    #[test]
    fn literal_matcher_is_case_insensitive_for_ascii() {
        let matcher = LiteralMatcher::new("Needle", true);
        assert!(matcher.is_match("find the nEeDlE here"));
        assert!(matcher.is_match("NEEDLE"));
        assert!(!matcher.is_match("nothing to find here"));
    }

    #[test]
    fn literal_matcher_is_case_insensitive_for_unicode() {
        let matcher = LiteralMatcher::new("Café", true);
        assert!(matcher.is_match("un CAFÉ noir"));
    }

    #[test]
    fn literal_matcher_handles_empty_needle_and_short_haystack() {
        assert!(LiteralMatcher::new("", false).is_match("anything"));
        let matcher = LiteralMatcher::new("longer", true);
        assert!(!matcher.is_match("long"));
    }

    #[test]
    fn fixed_ascii_ignore_case_finds_overlapping_candidates() {
        assert!(find_ascii_ignore_case(b"xxAxxabc", b"abc"));
        assert!(find_ascii_ignore_case(b"AAAaaa", b"aaaa"));
        assert!(!find_ascii_ignore_case(b"ab", b"abc"));
        assert!(find_ascii_ignore_case(b"anything", b""));
    }

    #[test]
    fn regex_matcher_respects_case_mode() {
        let sensitive = build_matcher("Needle", false, false).unwrap();
        assert!(!sensitive.is_match("needle"));

        let insensitive = build_matcher("Needle", false, true).unwrap();
        assert!(insensitive.is_match("needle"));
    }
}
