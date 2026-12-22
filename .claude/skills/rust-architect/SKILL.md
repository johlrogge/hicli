---
name: rust-architect
description: "Rust architecture reference library: patterns, lifetimes, error handling, async/tokio, type-driven design, embedded/Embassy, testing, tooling, ECS, Polylith."
user-invocable: false
---

# Rust Architect — Reference Library

Reference material for Rust design and code review. This skill has no procedure of its
own; the architect agent loads these files on demand. Read only the file relevant to the
question at hand.

- `.claude/skills/rust-architect/references/patterns.md` — newtype, typestate, builder, extension traits, RAII, interior mutability, strategy
- `.claude/skills/rust-architect/references/lifetimes.md` — lifetime rules, HRTB, borrow-checker debugging
- `.claude/skills/rust-architect/references/error-handling.md` — thiserror vs eyre/anyhow, layer-appropriate error design
- `.claude/skills/rust-architect/references/async-tokio.md` — runtime, channels, sync primitives, avoiding blocking
- `.claude/skills/rust-architect/references/type-driven-design.md` — illegal states unrepresentable, phantom types
- `.claude/skills/rust-architect/references/embedded.md` — Embassy on ESP32/Raspberry Pi
- `.claude/skills/rust-architect/references/testing.md` — TDD, rstest, proptest, test doubles
- `.claude/skills/rust-architect/references/tooling.md` — bacon, just
- `.claude/skills/rust-architect/references/ecs-beyond-games.md` — ECS for non-game domains
- `.claude/skills/rust-architect/references/polylith.md` — Polylith monorepo architecture

