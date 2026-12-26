# ternary-replay: Deterministic recording and replay of ternary experiments

Record sequences of ternary signals (positive/negative/neutral), serialize them, replay them from a seed, and compare recordings for bit-exact reproducibility.

## Why This Exists

When you're running agent experiments with ternary decisions, you need reproducibility. "Why did the agent choose X at step 47?" requires being able to replay the exact same sequence. This crate provides seeded deterministic RNG, recording data structures, replay engines, comparison tools, and a simple serialization format so you can store, retrieve, and verify experiment runs.

## Core Concepts

- **TernarySignal** — A value that is `Positive` (+1), `Negative` (−1), or `Neutral` (0). The fundamental unit of an experiment step.
- **Recording** — A named, seeded sequence of steps. Each step has an index, a signal, and optional metadata (key-value string pairs).
- **SeedRng** — A deterministic pseudo-random number generator using xorshift64. Same seed always produces the same sequence. Given the same seed, two `SeedRng` instances will produce identical ternary signals forever.
- **SeedManager** — A name-to-seed registry. Generate, register, look up, and remove seeds by name.
- **ReplayEngine** — Given a seed, regenerates the exact same ternary signal sequence. Can also check an existing recording against its seed.
- **ReplayComparison** — Compare two recordings step-by-step: match rate, cumulative score difference, signal distribution differences.
- **Serialization** — Recordings serialize to `"name:seed:v1,v2,v3,..."` format and deserialize back. Values are comma-separated i8 representations of signals.

## Quick Start

```toml
# Cargo.toml
[dependencies]
ternary-replay = "0.2"
```

```rust
use ternary_replay::*;

// Generate a recording from a seed
let mut engine = ReplayEngine::new(42);
let recording = engine.generate("experiment_alpha", 42, 100).unwrap();
println!("Generated {} steps, score: {}", recording.len(), recording.cumulative_score());

// Serialize and deserialize
let encoded = serialize_recording(&recording);
let decoded = deserialize_recording(&encoded).unwrap();
assert!(ReplayComparison::are_identical(&recording, &decoded));

// Check the recording against its seed, step by step
let replayed = engine.replay(&recording).unwrap();
assert!(ReplayComparison::are_identical(&recording, &replayed));

// Compare two different runs
let other = engine.generate("experiment_beta", 99, 100).unwrap();
let comparison = ReplayComparison::compare(&recording, &other);
println!("Match rate: {:.1}%", comparison.match_rate.unwrap_or(0.0) * 100.0);
```

## API Overview

| Type / Function | What it is |
|---|---|
| `TernarySignal` | Enum: `Positive`, `Negative`, `Neutral` |
| `Step` | One experiment step: index, signal, metadata |
| `Recording` | Named, seeded sequence of steps |
| `SeedRng` | Deterministic xorshift64 RNG producing ternary signals |
| `SeedManager` | Name-to-seed registry |
| `ReplayEngine` | Generates/replays recordings from seeds |
| `ReplayComparison` | Static methods: `compare`, `are_identical`, `distribution_diff` |
| `ComparisonResult` | Match rate, score difference, step counts |
| `serialize_recording` | Recording → `"name:seed:values"` string |
| `deserialize_recording` | String → `Option<Recording>` |

## How It Works

**SeedRng.** Uses xorshift64: state is a single `u64`. Each call to `next_u64` applies three shift-xor operations. `next_ternary` takes the result modulo 3 to map to one of the three signals. Seed 0 is remapped to a fixed nonzero constant (xorshift requires nonzero state).

**Recording.** Steps are appended in order with auto-incrementing indices. `cumulative_score` sums the i8 values of all signals. `signals()` extracts just the signal sequence as a flat vector.

**ReplayEngine.** `generate` creates a new recording by resetting the RNG to the given seed and drawing `steps` ternary signals. `replay` resets to the recording's seed, draws each step again and compares it with the stored signal. It returns the recording if all agree, or `ReplayError::Mismatch` for the first step that does not. Both refuse more steps than the limit (2^24, or less with `with_max_steps()`).

**Comparison.** `ReplayComparison::compare` does a pairwise comparison of signals at each step index, computing match rate (matching / total) and cumulative score difference. `are_identical` checks seed equality, length equality, and signal equality. `distribution_diff` returns the count differences for each signal type as `(positive_diff, negative_diff, neutral_diff)`.

**Serialization.** Format: `"<name>:<seed>:<v1>,<v2>,<v3>,..."` where each value is −1, 0, or 1. Empty recordings serialize as `"name:seed:"`. Step metadata follows in a fourth field as `step,key=value;...`. Separator characters inside names, keys and values are percent-escaped.

## Known Limitations

- **xorshift64 is not cryptographically secure.** Do not use `SeedRng` for security-sensitive purposes. The sequence is predictable given any output.
- **Replay only checks seeded recordings.** A recording written by hand, or changed afterwards, does not match its seed. `replay` says where; to read the stored signals use `signals()`.
- **No compression.** Serialization is plain text. A 1,000,000-step recording is roughly 3–4 MB. For large recordings, apply external compression.
- **Step-level metadata comparison not supported.** `ReplayComparison` compares signals only, not metadata. Two recordings with different metadata but identical signals are considered "identical."

## Use Cases

- **Experiment reproducibility.** Record an agent's ternary decisions, serialize the recording, and share the seed + name. Anyone can replay and verify the results.
- **Regression testing.** Store a known-good recording. After code changes, call `replay`. A `Mismatch` means the generator or the recording changed.
- **A/B testing.** Run two agents with different seeds, compare match rates and score differences. `distribution_diff` tells you if one agent favors positive signals over the other.

## Ecosystem Context

Used by `ternary-scheduling` (replay scheduled task outcomes), `ternary-metrics` (replay performance data), and `ternary-validation` (replay strategies against validation rules). No dependencies on other ternary crates.

## License

MIT

## See Also
- **ternary-archive** — related
- **ternary-chronicle** — related
- **ternary-event** — related
- **ternary-memory** — related
- **ternary-validation** — related

