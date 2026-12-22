# Planning with mikado-test

The operator decided (Ludwig, 2026-12-22) that every Rust repo plans with
[mikado-test](https://github.com/johlrogge/mikado-test) and tests its plan with it, and
that Ludwig shows the goals being worked on. This page says how hicli does that. It is
not built yet: issue 8 is the first slice.

## What goes where

- `VISION.md` says where hicli is going; `ROADMAP.md` names the releases and the
  current milestone. Both stay prose.
- The plan for the current milestone is a mikado-test specification, `tests/spec.rs`:
  a tree of goals whose leaves are claims that run. The goal is done when its claims
  pass; a prerequisite not built yet is a `#[goal]` that names nothing, or a claim
  whose body is `todo!()`, and it blocks what names it.
- `issues/` holds the work. An issue that builds part of the plan names the goal it
  moves; the spec's report says which goal is next.

## Setting it up

Nothing goes in `devenv.nix`: mikado-test is an ordinary dev-dependency, built by the
toolchain hicli already has.

```toml
# Cargo.toml
[dev-dependencies]
mikado-test = "0.4"
proptest = "1"

[[test]]
name = "spec"
harness = false
```

Records (`tests/spec.findings`, committed, and goals that name another crate's claims)
are on mikado-test's `develop` only until its 0.5.0. To use them before that:
`mikado-test = { git = "https://github.com/johlrogge/mikado-test", branch = "develop" }`
(one line; it finds `mikado-test-macros` itself).

A recipe runs it, so humans and agents run it the same way:

```just
# Run the plan: the goal tree, what is done and what to work on next.
spec *args:
    cargo test --test spec -- {{ args }}
```

## Writing the plan

```rust
use mikado_test::{check, example, goal, theory};
use proptest::prelude::*;

/// A word that names a command: what an object mother draws.
#[example]
fn command_name() -> impl Strategy<Value = CommandName> { /* … */ }

/// Over drawn values: what holds for every one.
#[theory]
fn a_parsed_command_round_trips(name: CommandName) { /* assert!(…) */ }

/// Specific outcomes, one case each.
#[check]
#[case::typo("evnt", "event")]
fn a_typo_suggests_the_command(#[case] typed: &str, #[case] meant: &str) { /* … */ }

/// Prose: what is true when it's done.
#[goal(depends_on(a_parsed_command_round_trips, a_typo_suggests_the_command))]
struct Release0_10(TestingACommandBody, CapturedRunOutput, InjectedEnvironment);

fn main() -> std::process::ExitCode { mikado_test::main() }
```

- The top goal is the current milestone; its fields are the themes, in order.
- A goal's doc comment is its prose: what a user can do once it is done.
- hicli's fixed sets map onto mikado-test's variants: a `Choice` enum's variants are
  the cases a claim runs over.
- Claims test through hicli's own seams, in process (`App::parse`, `cli!`,
  `cli_test!`), as every other test does.

## Running it

`just spec` runs the plan; `just test` runs it beside the libtest targets. Options
after `--`: `--emit goals` (the goal tree as Markdown), `--emit mermaid|dot`, `--full`,
`--times`, `--progress`, and filters. The report ends with the ranked frontier, "what
to work on next", and "goals: N done, M open"; below the themes, the goal nearest done
ranks first.

When a slice is planned, its goals and `todo!()` claims land first, with the operator's
OK on the plan; the slice is done when its goals are.
