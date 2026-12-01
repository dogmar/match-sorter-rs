//! remove-accents: replaces accented letters with their base letters, using
//! remove-accents' own table (`diacritics_table.rs`, generated from it).

use crate::diacritics_table::candidates;

/// Replaces each key of remove-accents' table found in `value`. Scanning left
/// to right, the first key in table order that matches at a position wins,
/// as with remove-accents' regex alternation.
pub(crate) fn remove(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(first) = rest.chars().next() {
        let replacement = candidates(first).iter().find(|(from, _)| rest.starts_with(from));
        match replacement {
            Some((from, to)) => {
                out.push_str(to);
                rest = &rest[from.len()..];
            }
            None => {
                out.push(first);
                rest = &rest[first.len_utf8()..];
            }
        }
    }
    out
}
