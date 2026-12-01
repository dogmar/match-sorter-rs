# match-sorter

A faithful Rust port of [match-sorter](https://github.com/kentcdodds/match-sorter):
filter a list down to the items that match a query, best matches first, in an
order that is simple to predict.

```rust
use match_sorter::{Options, match_sorter};

let items = ["apple", "banana", "grape"];
assert_eq!(match_sorter(&items, "ap", &Options::default()), [&"apple", &"grape"]);
```

## Ranking

Each item gets the best of these ranks, and items below the threshold
(`MATCHES` by default) are dropped:

| Rank                   | The value…                                      |
| ---------------------- | ----------------------------------------------- |
| `CASE_SENSITIVE_EQUAL` | equals the query                                |
| `EQUAL`                | equals the query, ignoring case                 |
| `STARTS_WITH`          | starts with the query                           |
| `WORD_STARTS_WITH`     | has a word (after a space) starting with it     |
| `CONTAINS`             | contains the query                              |
| `ACRONYM`              | has an acronym containing the query             |
| `MATCHES`              | has the query's letters in order, closer is better |

Ties go to the earlier key, then the earlier value within a key, then the
Unicode root collation of the matched value (JavaScript's `localeCompare`).
Accents are compared as their base letters unless `keep_diacritics` is set.

## Keys

Items that aren't strings are ranked by values that keys pull out of them:

```rust
use match_sorter::{Key, Options, match_sorter, rankings};

struct Tea { name: &'static str, aliases: Vec<String> }

let options = Options::with_keys([
    Key::new(|t: &Tea| t.name),
    Key::new(|t: &Tea| t.aliases.clone()).max_ranking(rankings::STARTS_WITH),
]);
```

A key can set `threshold`, `min_ranking` and `max_ranking`. Options also take
`threshold`, `keep_diacritics`, `base_sort` (the last tie-breaker) and `sorter`
(replaces sorting altogether). `match_sorter_with_rank_info` returns each
item's rank, matched value and key alongside it.

With the `json` feature, items can be `serde_json::Value` and keys can be
upstream's string paths: `Options::default().keys([Key::path("name.first")])`.

## Several words

As upstream suggests, match each word in turn so the order follows the first:

```rust
use match_sorter::{Options, match_sorter};

fn search<'i>(items: &'i [&'i str], query: &str) -> Vec<&'i str> {
    let mut words = query.split_whitespace();
    let Some(first) = words.next() else { return items.to_vec() };
    let mut found: Vec<&str> = match_sorter(items, first, &Options::default())
        .into_iter().copied().collect();
    for word in words {
        let kept: Vec<&str> = match_sorter(&found, word, &Options::default())
            .into_iter().copied().collect();
        found.retain(|item| kept.contains(item));
    }
    found
}
```

## Differences from upstream

The behaviour is upstream's, including its UTF-16 lengths and positions and the
[remove-accents](https://github.com/tyxla/remove-accents) table it uses for
diacritics. The API is Rust's:

- `key_index` is `None` where upstream has `-1`.
- `ranked_value` is always a string. Where upstream keeps a non-string value,
  this has its JavaScript string form.
- `Options::with_keys` takes any item type, so when no key matches an item it
  can't fall back to the item's string form and uses `""`. For your own types
  this changes nothing: upstream gives every object the same
  `"[object Object]"`, so unmatched items keep their input order either way.
  For types that do have a string form (strings, numbers, JSON values), start
  from `Options::default().keys(…)` to get upstream's fallback. The difference
  only shows with a `NO_MATCH` threshold.
- Keys are closures, or string paths with the `json` feature.
- A `sorter` sorts in place.

The default tie-breaker carries Unicode's collation data (via `icu_collator`),
which adds about 1.2 MB to a WebAssembly build.

## Keeping up with upstream

`upstream.json` pins the match-sorter release this port follows.
`scripts/sync-upstream.sh` regenerates everything derived from it:

- `src/diacritics_table.rs`, from the remove-accents version that release pins.
- `tests/fixtures/upstream.json`, made by running upstream's own test suite and
  recording every call with upstream's output. Our extra inputs in
  `tests/cases.json` are recorded the same way.

`cargo test` runs every fixture against the port (`tests/upstream.rs`). Upstream
tests that pass a function (a key, `baseSort` or `sorter`) need a Rust
equivalent there, matched by the function's source.

Every Monday, `.github/workflows/upstream.yml` checks for a new upstream
release. When there is one, it regenerates the files above on an
`upstream/vX.Y.Z` branch and opens a PR. The PR carries upstream's diff of
`src/index.ts` and its tests, the tests added or removed, and which ones fail
against the port. If regenerating fails, for example because upstream's tests
use a jest feature `scripts/extract-fixtures.mjs` doesn't stand in for, the PR
reports the error instead. CI doesn't run on PRs opened by that workflow, so
the PR reports its own test run. The workflow needs the repository setting
**Actions → General → Allow GitHub Actions to create and approve pull requests**.

The fixtures record collation from Node's ICU, so `.node-version` pins the exact
Node both workflows use.

## License

MIT. This is a port of match-sorter, © 2020 Kent C. Dodds, and includes data
from remove-accents, © 2015 Marin Atanasov. See [LICENSE](LICENSE).
