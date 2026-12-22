# Planning with mikado-test

The operator decided (Ludwig, 2026-12-22) that every Rust repo plans with
[mikado-test](https://github.com/johlrogge/mikado-test) and tests its plan with it, and
that Ludwig shows the goals being worked on. This page says how hicli does that. Issue 8
is the first slice: 0.10's plan, `tests/spec.rs`.

## What goes where

- `VISION.md` says where hicli is going; `ROADMAP.md` names the releases and the
  current milestone. Both stay prose.
- The plan for the current milestone is a mikado-test specification, `tests/spec.rs`:
  a tree of goals whose leaves are claims that run. The goal is done when its claims
  pass. A planned leaf, a prerequisite not built yet, is a `#[goal]` that names
  nothing, or a claim whose body hits `todo!()`, and it blocks what names it. A
  `#[check]` without cases runs nothing and so is todo too: every check takes
  `#[case::name(..)]` rows, and every theory draws from an `#[example]`.
- `issues/` holds the work. An issue that builds part of the plan names the goal it
  moves; the spec's report says which goal is next.

## Setting it up

Nothing goes in `devenv.nix`: mikado-test is an ordinary dev-dependency, built by the
toolchain hicli already has.

```toml
# Cargo.toml
[dev-dependencies]
mikado-test = "0.4"

[[test]]
name = "spec"
harness = false
```

`proptest = "1"` joins it with the first theory: an `#[example]` returns a proptest
`Strategy`. Until then the plan is checks alone.

Not used until mikado-test 0.5: records (`tests/spec.findings`, committed, and goals
that name another crate's claims) are on mikado-test's `develop` only until its 0.5.0.
To use them before that:
`mikado-test = { git = "https://github.com/johlrogge/mikado-test", branch = "develop" }`
(one line; it finds `mikado-test-macros` itself). hicli waits for the release.

A recipe runs it, so humans and agents run it the same way:

```just
# The plan: the goal tree, what is done and what to work on next.
# `just spec --emit goals`, `just spec --emit mermaid`.
[group: 'dev']
spec *args:
    cargo test --test spec -- {{ args }}
```

## Writing the plan

```rust
use mikado_test::{check, goal};

/// Prose: what is true when it's done. The top goal is the milestone.
#[goal]
#[name("0.10, testing")]
struct Release0_10(ARunsOutputIsAValue, TheReleaseIsPublished);

/// `App::run_captured` returns what `App::run` prints, and its exit code.
#[goal(depends_on(captured::a_run_is_captured_as_run_prints_it))]
#[name("A run's output is a value")]
struct ARunsOutputIsAValue;

/// 0.10.0 is cut: a planned leaf until its claim is built.
#[goal(depends_on(release::the_changelog_records_the_release))]
struct TheReleaseIsPublished;

mod captured {
    use super::check;
    /// What `run_captured` holds is what `run` prints, exactly.
    #[check]
    #[case::version(&["--version"], "Version: 1.2.3\n\n", "", 0)]
    #[case::a_runtime_failure(&["sync"], "", "Error: server unreachable\n", 1)]
    pub fn a_run_is_captured_as_run_prints_it(
        #[case] args: &[&str],
        #[case] stdout: &str,
        #[case] stderr: &str,
        #[case] code: u8,
    ) {
        let run = app().run_captured(args.iter().copied(), ok);
        assert_eq!((run.stdout(), run.stderr(), run.code()), (stdout, stderr, code));
    }
}

mod release {
    use super::check;
    /// CHANGELOG.md has a section for the release.
    #[check]
    #[case::v0_10("0.10.0")]
    pub fn the_changelog_records_the_release(#[case] version: &str) {
        let _ = version;
        todo!("#9: assert CHANGELOG.md has ## [0.10.0]")
    }
}

fn main() -> std::process::ExitCode { mikado_test::main() }
```

- The top goal is the current milestone; its fields are the themes, in order.
- A goal's doc comment is its prose: what a user can do once it is done.
- Fixed inputs are `#[case]` rows. When a claim must hold for every variant of an
  enum, the enum takes mikado-test's `#[derive(mikado_test::Variants)]` and an
  example draws it with `one_of!`. That is mikado-test's, separate from hicli's
  `Choice`, which is a set of words a CLI parses.
- A goal's `#[name("..")]` goes below `#[goal]`, where splitting the name into words
  reads badly (a possessive, `set_var`).
- Claims test through hicli's own seams, in process (`App::run_captured`,
  `App::parse`, `App::run_with_args`), with the argv an `&[&str]`: no subprocess, no
  `set_var`, no file I/O.

## Running it

`just spec` runs the plan, and `just test` runs it beside the libtest targets
(`cargo test --workspace` runs `harness = false` targets too). Options after `--`:
`--emit text|mermaid|dot|goals` (`goals` is the goal tree as Markdown), `--full`,
`--times`/`--no-times`, `--progress`, `--list`, and filters. The report ends with
"goals: N done, M open" and the frontier, by goal: what to work on next, the goal
nearest done first.

Only a failing node fails the run (exit 1); a todo or blocked node is the plan and
exits 0, and a graph that cannot run exits 2. What a node prints is captured and shown
only under a failing node. Anything committed from a run (a report pasted in a commit
or an issue) uses `--no-times`, so it does not change from run to run.

## Lifecycle

When a slice is planned, its goals land first, their leaves `todo!()` claims, with the
operator's OK on the plan. The issue that builds a leaf replaces its body with the real
claim; the slice is done when its goals are.

In mikado-test 0.4 each test target sees only its own nodes, so a goal cannot name a
claim in `tests/run_captured.rs`: the spec restates, in a few cases, what such a target
covers in full.
