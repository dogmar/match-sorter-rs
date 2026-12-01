//! A faithful Rust port of [match-sorter](https://github.com/kentcdodds/match-sorter):
//! filter a list down to the items that match a query, best matches first.
//!
//! ```
//! use match_sorter::{Options, match_sorter};
//!
//! let items = ["apple", "banana", "grape"];
//! assert_eq!(match_sorter(&items, "ap", &Options::default()), [&"apple", &"grape"]);
//! ```
//!
//! Items that aren't strings are ranked by the values their [`Key`]s pull out:
//!
//! ```
//! use match_sorter::{Key, Options, match_sorter, rankings};
//!
//! struct Tea { name: &'static str, alias: &'static str }
//! let teas = [
//!     Tea { name: "Earl Grey", alias: "A" },
//!     Tea { name: "Assam", alias: "B" },
//! ];
//! let options = Options::with_keys([
//!     Key::new(|t: &Tea| t.name),
//!     Key::new(|t: &Tea| t.alias).max_ranking(rankings::STARTS_WITH),
//! ]);
//! let names: Vec<_> = match_sorter(&teas, "a", &options).iter().map(|t| t.name).collect();
//! assert_eq!(names, ["Assam", "Earl Grey"]);
//! ```
//!
//! Ranking, tie-breaking and diacritics all follow upstream, and upstream's own
//! test suite runs against this crate (see `tests/upstream.rs`). Like upstream,
//! lengths and positions are counted in UTF-16 code units, and the default
//! tie-breaker compares with the Unicode root collation, as JavaScript's
//! `localeCompare` does.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::sync::OnceLock;

use icu_collator::CollatorBorrowed;
use icu_collator::options::CollatorOptions;

mod diacritics;

/// The README's examples, compiled and run as doctests.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;

#[rustfmt::skip]
mod diacritics_table;
#[cfg(feature = "json")]
pub mod json;
mod rank;

/// How well a value matches the query. Higher is better; see [`rankings`].
///
/// Values between [`rankings::MATCHES`] and `MATCHES + 1` say how closely
/// together a loose match's characters sit.
pub type Rank = f64;

/// The ranks a match can get, best first.
pub mod rankings {
    use super::Rank;

    /// The value equals the query, case included.
    pub const CASE_SENSITIVE_EQUAL: Rank = 7.0;
    /// The value equals the query, ignoring case.
    pub const EQUAL: Rank = 6.0;
    /// The value starts with the query.
    pub const STARTS_WITH: Rank = 5.0;
    /// A word in the value (after a space) starts with the query.
    pub const WORD_STARTS_WITH: Rank = 4.0;
    /// The value contains the query.
    pub const CONTAINS: Rank = 3.0;
    /// The value's acronym contains the query.
    pub const ACRONYM: Rank = 2.0;
    /// The query's characters appear in the value in order.
    pub const MATCHES: Rank = 1.0;
    /// No match.
    pub const NO_MATCH: Rank = 0.0;
}

/// Something that can be ranked as a string when no [`Key`]s are given.
pub trait MatchStr {
    /// The string to rank.
    fn match_str(&self) -> Cow<'_, str>;
}

impl MatchStr for str {
    fn match_str(&self) -> Cow<'_, str> {
        Cow::Borrowed(self)
    }
}

impl MatchStr for String {
    fn match_str(&self) -> Cow<'_, str> {
        Cow::Borrowed(self)
    }
}

impl MatchStr for Cow<'_, str> {
    fn match_str(&self) -> Cow<'_, str> {
        Cow::Borrowed(self)
    }
}

impl<T: MatchStr + ?Sized> MatchStr for &T {
    fn match_str(&self) -> Cow<'_, str> {
        (**self).match_str()
    }
}

impl<T: MatchStr + ?Sized> MatchStr for Box<T> {
    fn match_str(&self) -> Cow<'_, str> {
        (**self).match_str()
    }
}

impl<T: MatchStr + ?Sized> MatchStr for std::rc::Rc<T> {
    fn match_str(&self) -> Cow<'_, str> {
        (**self).match_str()
    }
}

impl<T: MatchStr + ?Sized> MatchStr for std::sync::Arc<T> {
    fn match_str(&self) -> Cow<'_, str> {
        (**self).match_str()
    }
}

/// What a [`Key`]'s getter can return: no values, one, or several.
pub trait KeyValues {
    /// The values, in order. Their position breaks ties between equal ranks.
    fn into_key_values(self) -> Vec<String>;
}

impl KeyValues for String {
    fn into_key_values(self) -> Vec<String> {
        vec![self]
    }
}

impl KeyValues for &str {
    fn into_key_values(self) -> Vec<String> {
        vec![self.to_owned()]
    }
}

impl KeyValues for Cow<'_, str> {
    fn into_key_values(self) -> Vec<String> {
        vec![self.into_owned()]
    }
}

impl<V: KeyValues> KeyValues for Option<V> {
    fn into_key_values(self) -> Vec<String> {
        self.map(KeyValues::into_key_values).unwrap_or_default()
    }
}

impl<S: Into<String>> KeyValues for Vec<S> {
    fn into_key_values(self) -> Vec<String> {
        self.into_iter().map(Into::into).collect()
    }
}

impl<S: Into<String>, const N: usize> KeyValues for [S; N] {
    fn into_key_values(self) -> Vec<String> {
        self.into_iter().map(Into::into).collect()
    }
}

type Getter<'a, T> = Box<dyn Fn(&T) -> Vec<String> + 'a>;

/// Where to find the values to rank in an item, and limits on their rank.
pub struct Key<'a, T> {
    values: Getter<'a, T>,
    threshold: Option<Rank>,
    min_ranking: Rank,
    max_ranking: Rank,
}

impl<'a, T> Key<'a, T> {
    /// A key whose values come from `get`.
    pub fn new<V: KeyValues>(get: impl Fn(&T) -> V + 'a) -> Self {
        Key {
            values: Box::new(move |item| get(item).into_key_values()),
            threshold: None,
            min_ranking: f64::NEG_INFINITY,
            max_ranking: f64::INFINITY,
        }
    }

    /// The rank this key's best value needs for the item to be kept, in place
    /// of [`Options::threshold`].
    pub fn threshold(mut self, threshold: Rank) -> Self {
        self.threshold = Some(threshold);
        self
    }

    /// Raises any match through this key to at least `rank`.
    pub fn min_ranking(mut self, rank: Rank) -> Self {
        self.min_ranking = rank;
        self
    }

    /// Caps matches through this key at `rank`.
    pub fn max_ranking(mut self, rank: Rank) -> Self {
        self.max_ranking = rank;
        self
    }
}

/// A kept item with how it ranked.
#[derive(Debug, Clone, PartialEq)]
pub struct RankedItem<'i, T> {
    /// The item.
    pub item: &'i T,
    /// Its position in the input.
    pub index: usize,
    /// The value that gave it its rank: the item itself without keys, or when
    /// no key matched (see [`Options::with_keys`]).
    pub ranked_value: String,
    /// Its rank.
    pub rank: Rank,
    /// The position in the keys of the key that gave the rank; `None` without
    /// keys or without a match.
    pub key_index: Option<usize>,
    /// The threshold of the key that gave the rank, if it had one.
    pub key_threshold: Option<Rank>,
    /// The ranked value's position among its key's values.
    key_value_index: Option<usize>,
}

type BaseSort<'a, T> = Box<dyn Fn(&RankedItem<'_, T>, &RankedItem<'_, T>) -> Ordering + 'a>;
type Sorter<'a, T> = Box<dyn Fn(&mut Vec<RankedItem<'_, T>>) + 'a>;

/// How to rank and sort.
pub struct Options<'a, T> {
    keys: Option<Vec<Key<'a, T>>>,
    item_str: Option<for<'x> fn(&'x T) -> Cow<'x, str>>,
    threshold: Option<Rank>,
    keep_diacritics: bool,
    base_sort: Option<BaseSort<'a, T>>,
    sorter: Option<Sorter<'a, T>>,
}

impl<T: MatchStr> Default for Options<'_, T> {
    /// Ranks each item as a string.
    fn default() -> Self {
        Options {
            item_str: Some(|item| item.match_str()),
            ..Options::empty()
        }
    }
}

impl<'a, T> Options<'a, T> {
    fn empty() -> Self {
        Options {
            keys: None,
            item_str: None,
            threshold: None,
            keep_diacritics: false,
            base_sort: None,
            sorter: None,
        }
    }

    /// Ranks each item by the best of its keys' values.
    ///
    /// For your own types, this ranks exactly as upstream ranks objects. An
    /// item that no key matches gets an empty `ranked_value`. Upstream gives
    /// every object the same `"[object Object]"`, so in both cases unmatched
    /// items tie and keep their input order.
    ///
    /// Types that have a string form (strings, numbers, JSON values) should
    /// start from `Options::default().keys(…)` instead, which falls back to
    /// that string form as upstream does. With `with_keys` they'd get `""`,
    /// which only changes their order with a [`threshold`](Self::threshold)
    /// of `NO_MATCH`.
    pub fn with_keys(keys: impl IntoIterator<Item = Key<'a, T>>) -> Self {
        Options::empty().keys(keys)
    }

    /// Ranks each item by the best of its keys' values. Earlier keys win ties.
    pub fn keys(mut self, keys: impl IntoIterator<Item = Key<'a, T>>) -> Self {
        self.keys = Some(keys.into_iter().collect());
        self
    }

    /// The rank an item needs to be kept. Defaults to [`rankings::MATCHES`].
    pub fn threshold(mut self, threshold: Rank) -> Self {
        self.threshold = Some(threshold);
        self
    }

    /// Compares accented letters as themselves rather than as their base letters.
    pub fn keep_diacritics(mut self, keep: bool) -> Self {
        self.keep_diacritics = keep;
        self
    }

    /// Breaks ties left after rank, key and value position. Defaults to
    /// [`default_base_sort`].
    pub fn base_sort(
        mut self,
        base_sort: impl Fn(&RankedItem<'_, T>, &RankedItem<'_, T>) -> Ordering + 'a,
    ) -> Self {
        self.base_sort = Some(Box::new(base_sort));
        self
    }

    /// Replaces all sorting: gets the kept items in input order and may
    /// reorder or drop them.
    pub fn sorter(mut self, sorter: impl Fn(&mut Vec<RankedItem<'_, T>>) + 'a) -> Self {
        self.sorter = Some(Box::new(sorter));
        self
    }
}

/// The items that match `value`, best first.
pub fn match_sorter<'i, T>(items: &'i [T], value: &str, options: &Options<'_, T>) -> Vec<&'i T> {
    match_sorter_with_rank_info(items, value, options)
        .into_iter()
        .map(|r| r.item)
        .collect()
}

/// The items that match `value`, best first, with how each ranked.
pub fn match_sorter_with_rank_info<'i, T>(
    items: &'i [T],
    value: &str,
    options: &Options<'_, T>,
) -> Vec<RankedItem<'i, T>> {
    let query = rank::Query::new(value, options.keep_diacritics);
    let threshold = options.threshold.unwrap_or(rankings::MATCHES);
    let mut matched: Vec<RankedItem<'i, T>> = items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| {
            let ranked = highest_ranking(item, index, &query, options);
            (ranked.rank >= ranked.key_threshold.unwrap_or(threshold)).then_some(ranked)
        })
        .collect();
    match &options.sorter {
        Some(sorter) => sorter(&mut matched),
        None => {
            let base_sort = |a: &RankedItem<'_, T>, b: &RankedItem<'_, T>| match &options.base_sort {
                Some(base_sort) => base_sort(a, b),
                None => default_base_sort(a, b),
            };
            matched.sort_by(|a, b| sort_ranked_values(a, b, base_sort));
        }
    }
    matched
}

/// The default tie-breaker: compares ranked values with the Unicode root
/// collation, like JavaScript's `localeCompare`.
pub fn default_base_sort<T>(a: &RankedItem<'_, T>, b: &RankedItem<'_, T>) -> Ordering {
    static COLLATOR: OnceLock<CollatorBorrowed<'static>> = OnceLock::new();
    COLLATOR
        .get_or_init(|| {
            CollatorBorrowed::try_new(Default::default(), CollatorOptions::default())
                .expect("compiled collation data for the root locale")
        })
        .compare(&a.ranked_value, &b.ranked_value)
}

fn highest_ranking<'i, T>(
    item: &'i T,
    index: usize,
    query: &rank::Query,
    options: &Options<'_, T>,
) -> RankedItem<'i, T> {
    let item_str = || options.item_str.map(|f| f(item).into_owned()).unwrap_or_default();
    let Some(keys) = &options.keys else {
        let ranked_value = item_str();
        return RankedItem {
            item,
            index,
            rank: query.rank(&ranked_value),
            ranked_value,
            key_index: None,
            key_threshold: options.threshold,
            key_value_index: Some(0),
        };
    };
    let mut best = RankedItem {
        item,
        index,
        ranked_value: String::new(),
        rank: rankings::NO_MATCH,
        key_index: None,
        key_threshold: options.threshold,
        key_value_index: None,
    };
    let mut matched_value = None;
    for (key_index, key) in keys.iter().enumerate() {
        for (value_index, value) in (key.values)(item).into_iter().enumerate() {
            let mut rank = query.rank(&value);
            if rank < key.min_ranking && rank >= rankings::MATCHES {
                rank = key.min_ranking;
            } else if rank > key.max_ranking {
                rank = key.max_ranking;
            }
            if rank > best.rank {
                best.rank = rank;
                best.key_index = Some(key_index);
                best.key_value_index = Some(value_index);
                best.key_threshold = key.threshold;
                matched_value = Some(value);
            }
        }
    }
    best.ranked_value = matched_value.unwrap_or_else(item_str);
    best
}

fn sort_ranked_values<T>(
    a: &RankedItem<'_, T>,
    b: &RankedItem<'_, T>,
    base_sort: impl Fn(&RankedItem<'_, T>, &RankedItem<'_, T>) -> Ordering,
) -> Ordering {
    if a.rank != b.rank {
        return if a.rank > b.rank {
            Ordering::Less
        } else {
            Ordering::Greater
        };
    }
    if a.key_index != b.key_index {
        return a.key_index.cmp(&b.key_index);
    }
    if a.key_value_index != b.key_value_index {
        return a.key_value_index.cmp(&b.key_value_index);
    }
    base_sort(a, b)
}
