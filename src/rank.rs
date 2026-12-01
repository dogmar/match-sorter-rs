//! `getMatchRanking` and its helpers. Like upstream, lengths, positions and
//! characters are UTF-16 code units.

use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};

use crate::{Rank, diacritics, rankings};

const SPACE: u16 = b' ' as u16;
const HYPHEN: u16 = b'-' as u16;

/// The query, prepared once for ranking every value against it.
pub(crate) struct Query {
    keep_diacritics: bool,
    prepared: String,
    prepared_len: usize,
    lower: Vec<u16>,
}

impl Query {
    pub(crate) fn new(value: &str, keep_diacritics: bool) -> Self {
        let prepared = prepare(value, keep_diacritics);
        Query {
            keep_diacritics,
            prepared_len: prepared.encode_utf16().count(),
            lower: prepared.to_lowercase().encode_utf16().collect(),
            prepared,
        }
    }

    /// How well the query matches `value`.
    pub(crate) fn rank(&self, value: &str) -> Rank {
        let test = prepare(value, self.keep_diacritics);

        // too long
        if self.prepared_len > test.encode_utf16().count() {
            return rankings::NO_MATCH;
        }
        if test == self.prepared {
            return rankings::CASE_SENSITIVE_EQUAL;
        }

        let test: Vec<u16> = test.to_lowercase().encode_utf16().collect();
        let query = &self.lower[..];
        let first = index_of(&test, query, 0);

        if test.len() == query.len() && first == Some(0) {
            return rankings::EQUAL;
        }
        if first == Some(0) {
            return rankings::STARTS_WITH;
        }

        let mut found = first;
        while let Some(i) = found {
            if i > 0 && test[i - 1] == SPACE {
                return rankings::WORD_STARTS_WITH;
            }
            found = index_of(&test, query, i + 1);
        }

        if first.is_some() {
            return rankings::CONTAINS;
        } else if query.len() == 1 {
            // a single character that isn't in the value at all
            return rankings::NO_MATCH;
        }

        if index_of(&acronym(&test), query, 0).is_some() {
            return rankings::ACRONYM;
        }

        closeness_ranking(&test, query)
    }
}

/// Composes to NFC and, unless they're kept, replaces diacritics.
fn prepare(value: &str, keep_diacritics: bool) -> String {
    let composed = match is_nfc_quick(value.chars()) {
        IsNormalized::Yes => value.to_owned(),
        _ => value.nfc().collect(),
    };
    if keep_diacritics {
        composed
    } else {
        diacritics::remove(&composed)
    }
}

/// JavaScript's `indexOf`: the first position at or after `from` where
/// `needle` occurs.
fn index_of(haystack: &[u16], needle: &[u16], from: usize) -> Option<usize> {
    let from = from.min(haystack.len());
    if needle.is_empty() {
        return Some(from);
    }
    haystack[from..]
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|i| i + from)
}

/// The first character of each segment, where segments start at the
/// beginning and after runs of spaces or hyphens.
fn acronym(value: &[u16]) -> Vec<u16> {
    let is_delimiter = |c: u16| c == SPACE || c == HYPHEN;
    let mut previous = SPACE;
    let mut acronym = Vec::new();
    for &c in value {
        if is_delimiter(previous) && !is_delimiter(c) {
            acronym.push(c);
        }
        previous = c;
    }
    acronym
}

/// Between `MATCHES` and `MATCHES + 1`: closer when the query's characters
/// sit close together in the value. `NO_MATCH` if they don't all appear in order.
fn closeness_ranking(test: &[u16], query: &[u16]) -> Rank {
    let mut in_order = 0usize;
    let mut find = |c: u16, from: usize| {
        let found = test[from..].iter().position(|&t| t == c)?;
        in_order += 1;
        Some(from + found + 1)
    };
    let Some(first) = find(query[0], 0) else {
        return rankings::NO_MATCH;
    };
    let mut position = first;
    for &c in &query[1..] {
        match find(c, position) {
            Some(next) => position = next,
            None => return rankings::NO_MATCH,
        }
    }
    let spread = (position - first) as f64;
    let in_order_percentage = in_order as f64 / query.len() as f64;
    rankings::MATCHES + in_order_percentage * (1.0 / spread)
}
