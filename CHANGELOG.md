# Changelog

## 0.2.0

- `replay` now checks the recorded signals against the seed and returns the first step that differs. Before, it ignored them.
- `generate` and `replay` return `Result`. Going over the step limit (2^24 by default) is an error, not a shortened recording.
- Saved recordings keep step metadata, and names with `:` load again.
- Seed 0 no longer gives the same sequence as seed 1.
- `SeedManager::generate` no longer overwrites a registered name; `register` returns the old seed.
- `match_rate` is `None` for two empty recordings; `distribution_diff` returns `i64`.

## 0.1.0

First release.
