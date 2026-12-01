# GitHub repo name for the Rust port of match-sorter

Researched 2026-12-01.

## Question

This crate is a Rust port of the JavaScript library
[`kentcdodds/match-sorter`](https://github.com/kentcdodds/match-sorter). It will be published to crates.io
as `match-sorter` and hosted under the `dogmar` GitHub account. What should the GitHub repo be called so that
it's clear this is the Rust version? The candidates are `match-sorter-rs`, `match-sorter-rust`,
`rust-match-sorter`, `rs-match-sorter` and plain `match-sorter`.

## What the official guidance says

- **The Rust API Guidelines cover crate names, not repo names.** Under C-CASE they say: "Crate names should not
  use `-rs` or `-rust` as a suffix or prefix. Every crate is Rust! It serves no purpose to remind users of this
  constantly." The page doesn't mention repositories at all.
  ([naming.html#casing-conforms-to-rfc-430-c-case](https://rust-lang.github.io/api-guidelines/naming.html#casing-conforms-to-rfc-430-c-case),
  [source](https://github.com/rust-lang/api-guidelines/blob/master/src/naming.md))
- **The crate-name convention itself is still marked "unclear".** The guidelines link that entry to
  [api-guidelines#29](https://github.com/rust-lang/api-guidelines/issues/29), which has not reached consensus
  on kebab-case or snake_case. One commenter there says "you should shun `-rs` suffixes and `rust-` prefixes",
  but again only for crate or package names. Nobody in the thread discusses repo names.
- **RFC 430 says only this about crates:** "`snake_case` (but prefer single word)". It doesn't mention `-rs` or
  `-rust`. ([RFC 430](https://rust-lang.github.io/rfcs/0430-finalizing-naming-conventions.html))
- **Cargo doesn't tie the repo to the package name.** `name` must use "only alphanumeric characters or `-` or
  `_`", and crates.io adds rules on top (ASCII only, no reserved names, at most 64 characters). `repository` is
  just "a URL to the source repository for your package". Nothing requires the two to match.
  ([Cargo manifest: name](https://doc.rust-lang.org/cargo/reference/manifest.html#the-name-field),
  [repository](https://doc.rust-lang.org/cargo/reference/manifest.html#the-repository-field))
- **crates.io gives names out first come, first served,** and its policies forbid name squatting and
  impersonation. They say nothing about what the repo is called.
  ([policies page source](https://github.com/rust-lang/crates.io/blob/main/svelte/src/routes/policies/%2Bpage.svelte),
  live at [crates.io/policies](https://crates.io/policies))

**Bottom line:** the "no `-rs`/`-rust`" rule applies to the crate name. Keeping the crate as `match-sorter`
follows it. No first-party Rust, Cargo or crates.io source sets a rule for the repo name.

## Observed practice

The `repository` values below come from the crates.io API (`https://crates.io/api/v1/crates/<name>`), fetched
2026-12-01. "Style" describes the repo name, or the org name where that is the part that carries the Rust marker.

### Ports or reimplementations of non-Rust libraries that keep the original name

| Crate | Origin | Repo | Style |
|---|---|---|---|
| `handlebars` | JS Handlebars | https://github.com/sunng87/handlebars-rust | `-rust` |
| `liquid` | Ruby Liquid | https://github.com/cobalt-org/liquid-rust | `-rust` |
| `cuid` / `cuid2` | JS cuid | https://github.com/mplanchard/cuid-rust | `-rust` |
| `markdown` | JS micromark | https://github.com/wooorm/markdown-rs | `-rs` |
| `mdxjs` | JS mdx-js | https://github.com/wooorm/mdxjs-rs | `-rs` |
| `ulid` | JS ulid spec/lib | https://github.com/dylanhart/ulid-rs | `-rs` |
| `json5` | JSON5 (JS) | https://github.com/callum-oakley/json5-rs | `-rs` |
| `fake` | faker libraries | https://github.com/cksac/fake-rs | `-rs` |
| `slug` | slug libraries | https://github.com/Stebalien/slug-rs | `-rs` |
| `mustache` | Mustache | https://github.com/nickel-org/rust-mustache | `rust-` |
| `unidecode` | Perl Text::Unidecode | https://github.com/chowdhurya/rust-unidecode/ | `rust-` |
| `ansi-escapes` | JS sindresorhus/ansi-escapes | https://github.com/LinusU/rust-ansi-escapes | `rust-` |
| `sourcemap` | Source Map spec | https://github.com/getsentry/rust-sourcemap | `rust-` |
| `url` | WHATWG URL | https://github.com/servo/rust-url | `rust-` |
| `nanoid` | JS nanoid | https://github.com/mrdimidium/nanoid | same |
| `Inflector` | Rails inflector | https://github.com/whatisinternet/inflector | same |
| `path-clean` | Go `path.Clean` | https://github.com/danreeves/path-clean | same |
| `fuse-rust` | JS Fuse.js | https://github.com/Blakeinstein/fuse-rust | same (but the crate breaks C-CASE) |
| `dotenv` | Ruby/JS dotenv | https://github.com/dotenv-rs/dotenv | same repo, `-rs` org |

### Bindings to C libraries

| Crate | Repo | Style |
|---|---|---|
| `git2` | https://github.com/rust-lang/git2-rs | `-rs` |
| `flate2` | https://github.com/rust-lang/flate2-rs | `-rs` |
| `zstd` | https://github.com/gyscos/zstd-rs | `-rs` |
| `lz4` | https://github.com/10xGenomics/lz4-rs | `-rs` |
| `bzip2` | https://github.com/trifectatechfoundation/bzip2-rs | `-rs` |
| `xz2` | https://github.com/alexcrichton/xz2-rs | `-rs` |
| `ncurses` | https://github.com/jeaye/ncurses-rs | `-rs` |
| `winapi` | https://github.com/retep998/winapi-rs | `-rs` |
| `curl` | https://github.com/sagebind/curl-rust | `-rust` |
| `openssl` | https://github.com/rust-openssl/rust-openssl | `rust-` |
| `sdl2` | https://github.com/Rust-SDL2/rust-sdl2 | `rust-` |
| `postgres` (native protocol client) | https://github.com/rust-postgres/rust-postgres | `rust-` |

### Original Rust libraries, for contrast

`regex` (https://github.com/rust-lang/regex), `pest` (https://github.com/pest-parser/pest), `nom`
(https://github.com/rust-bakery/nom), `tera` (https://github.com/Keats/tera), `semver`
(https://github.com/dtolnay/semver), `glob` (https://github.com/rust-lang/glob), `fuzzy-matcher`
(https://github.com/lotabout/fuzzy-matcher) and `nucleo` (https://github.com/helix-editor/nucleo) all use the
crate name as the repo name. A few that started under a different name kept a marker: `strsim`
(https://github.com/rapidfuzz/strsim-rs) and `lru` (https://github.com/jeromefroe/lru-rs). Others put the marker
on the org instead: `serde_json` (https://github.com/serde-rs/json), `toml` (https://github.com/toml-rs/toml),
`clap` (https://github.com/clap-rs/clap), `uuid` (https://github.com/uuid-rs/uuid) and `image`
(https://github.com/image-rs/image).

### Tally (19 ports and 12 bindings above)

- **Ports:** `-rs` 6, `rust-` 5, `-rust` 3, same as crate 5 (one of them only because the crate name already
  ends in `-rust`).
- **Bindings:** `-rs` 8, `rust-` 3, `-rust` 1.
- `rs-` as a prefix appears nowhere in this sample.
- When a project wants a Rust marker in the repo name, `-rs` is the most common choice. The `rust-lang` org
  uses it for its own crates (`git2-rs`, `flate2-rs`). Original Rust libraries usually leave the marker out
  entirely.
- **Port vs binding:** bindings use a marker nearly every time, because the bare name belongs to the C
  project. Ports are more mixed but still mostly use one. Neither group has a distinct style of its own.

### Collision check (2026-12-01)

- `match-sorter` and `match_sorter` aren't on crates.io
  ([API](https://crates.io/api/v1/crates/match-sorter) returns "crate `match-sorter` does not exist").
- A different crate, [`matchsorter`](https://crates.io/api/v1/crates/matchsorter) ("Fuzzy string matching and
  sorting, inspired by match-sorter", v0.2.0, created 2026-02-21), lives at
  https://github.com/AetherXHub/matchsorter. A distinct repo name helps keep the two apart.
- `dogmar/match-sorter` and `dogmar/match-sorter-rs` both returned 404 from the GitHub API. They are either
  free or private.

## Recommendation: `dogmar/match-sorter-rs`

1. **It follows the guidelines.** The crate keeps the original name and has no `-rs`, which satisfies C-CASE.
   The `-rs` is only on the repo, a place the guidelines don't address.
2. **It is the most common marker in practice,** for both ports and bindings. The Rust project uses it for its
   own repos (`rust-lang/git2-rs`, `rust-lang/flate2-rs`).
3. **There is a close precedent:** a JS library ported to Rust under the same crate name, with an `-rs` repo
   (`wooorm/markdown-rs` for micromark, `wooorm/mdxjs-rs`).
4. **A suffix keeps the upstream name first,** so the repo sorts and autocompletes next to `match-sorter`.
   That makes the relationship to `kentcdodds/match-sorter` obvious, which `rust-match-sorter` does less well.
5. `match-sorter-rust` is a reasonable second choice (`handlebars-rust`, `curl-rust`), just less common and
   longer. `rs-match-sorter` has no precedent in the sample. Plain `match-sorter` is common for original Rust
   crates (and `nanoid` uses it), but it doesn't meet the goal of signalling the Rust version.

**Follow-up if adopted:** `Cargo.toml` currently has `repository = "https://github.com/dogmar/match-sorter"`.
It needs to change to `https://github.com/dogmar/match-sorter-rs` before the first publish, because crates.io
shows this URL on the crate page.

## Open questions

- Is a `dogmar/match-sorter` repo already private? The 404 can't tell "missing" from "private". If it exists,
  renaming it keeps redirects for git operations, issues and stars, but not for GitHub Pages URLs or for
  Actions referenced by the old name.
  ([GitHub docs: renaming a repository](https://docs.github.com/en/repositories/creating-and-managing-repositories/renaming-a-repository))
- The sample is hand-picked popular crates, not a random sample of crates.io. It shows common practice, but the
  counts aren't statistically representative.
- Should the README or crate description name `kentcdodds/match-sorter` as upstream, so people looking at the
  `matchsorter` crate can find this one too? That is a discoverability question, not a naming one.
