# hicli

**CLI-enable your code.** A standalone, crates.io-publishable Rust framework for
building modular CLIs: one subcommand = one documented function (`#[command]`),
groups are annotated modules (`#[group]`, inline or file), arguments are types (`#[derive(Arg)] #[arg(positional = "…")]`, or
`#[derive(Bpaf, Arg)]`; completion attached to the type), composed into a command tree with `app!` instead of a central
hand-written dispatch `match`. Built on [`bpaf`](https://docs.rs/bpaf).

The crate and its vocabulary were renamed by
[ADR-007](docs/adr/007-hicli-and-the-command-attribute.md), which is the
dictionary between the older ADRs' words and today's names.

The full design — API surface, rationale, scope, verification plan — lives in
[`docs/PLAN.md`](docs/PLAN.md). Read that before making architectural changes; this
file covers conventions and day-to-day workflow, not design.

Roadmap and current milestone: [`ROADMAP.md`](ROADMAP.md).

## Ludwig

This repo works through Ludwig, the bus and page that coordinate Joakim's repos. Run `ludwig guide` at the start of a session, and again when told to: how a session talks to Joakim and to other repos, and uses its inbox. Local issues live in `issues/` (`just issues`; the format is in `issues/README.md`).

## Environment

This project runs in an immutable Nix environment managed by devenv.
**Do NOT** run `pip install`, `npm install -g`, `cargo install`, `brew install`,
`apt-get install`, or any other imperative package manager.
If a tool or package is missing, add it to `devenv.nix` and re-enter the shell.
All tools, packages, hooks, and services are declared in `devenv.nix`.

The Rust toolchain is stable (pinned in `devenv.nix`, currently 1.99.0) with
`rustc`, `cargo`, `clippy`, `rustfmt`, and `rust-analyzer`. No nightly features —
hicli targets stable-Rust consumers (moniker, mdma-cli, ctx).

## Conventions

Task runner: `just` (see `justfile` for the full list; `just --list` to enumerate).

| Command | What it does |
|---|---|
| `just build` | `cargo build --workspace --all-targets` |
| `just test` | `cargo test --workspace` |
| `just clippy` | `cargo clippy --workspace --all-targets -- -D warnings` |
| `just fmt` | `cargo fmt --all` |
| `just fmt-check` | `cargo fmt --all -- --check` |
| `just doc` | `cargo doc --no-deps` |
| `just check-no-default` | `cargo check --workspace --all-targets --no-default-features` |
| `just ci` | `fmt-check` + `clippy` + `check-no-default` + `test` — mirrors what CI runs |
| `just clean` | `cargo clean` |

Run `just ci` before considering any change done.

### Crate conventions (see `docs/PLAN.md` for the why)

- **Stable Rust only.** No nightly-only features, ever — this is a dependency other
  stable-toolchain CLIs pin.
- **`bpaf` is re-exported, not wrapped opaquely.** Don't hide `bpaf` types behind
  newtypes without a reason spelled out in `docs/PLAN.md`. The one exception is
  `App::parse`'s error, a `Stop` (ADR-021), for the reasons in PLAN.md's
  *`App::parse` returns `Stop`, not bpaf's `ParseFailure`* — and even there bpaf's
  own failure is one call away (`into_bpaf`), and `App::into_parser` stays raw bpaf. Consumers using
  `#[derive(Bpaf)]` (for what spelled and composed types do not cover — guards,
  `some`, a fallback shown in help) also add
  `bpaf = "0.9"` directly (the derive expands to `::bpaf::…` paths that don't
  resolve through a re-export) — hicli states the required version, cargo
  unifies it; see ADR-004. A type spelled by hicli's `#[derive(Arg)]
  #[arg(positional|long|short …)]` expands to `::hicli::bpaf::…` only and needs
  no direct dependency (ADR-016).
- **Testability is first-class and in-process.** No subprocess spawning in tests —
  drive parsers with an arg slice via `App::parse` / the `cli!` / `cli_test!` macros.
- **An argument is a type.** hicli ships no `Arg` impls — a primitive in a
  command's signature (`fn create(name: String, ctx: &Ctx)`) is a compile error by
  design, teaching the newtype pattern at the point it is broken; see ADR-006.
- **Subtractive scope.** `docs/PLAN.md`'s "v1 scope (subtractive)" section is
  authoritative. Earned mechanisms (ADR-004, ADR-005, ADR-006): `#[command]`
  (leaves the function untouched, adds a handle, calls `<T as Arg>::parser()` per
  owned param), `#[group]` (an annotated module, children discovered by source
  order — no list), `#[group]` on a file-module declaration (ADR-010),
  `commands!` (a bare path names a handle), `Arg` + `#[derive(Arg)]` +
  `#[arg(complete = …)]`/`files`/`dirs` (an argument is a type that parses
  itself, and completion attaches to that type once and is inherited by every
  command that takes it) — because moniker's pain justified each — and the
  `alias`/`hide` keys, the doc comment's `# Examples` footer plus
  `App::about`/`App::version` (ADR-008), and `completion_script` (ADR-009),
  because mdma-cli's migration from clap justified them — as it did
  group-level currying (`#[group(args = T)]`, `#[group(curried = T)]`,
  `#[command(curried)]`) and a group's `#[command(default)]` (ADR-011),
  and `Into<Failure>` error returns, so `?` works (ADR-012), and
  hicli-rendered usage lines with `App::bin_name` (ADR-013), and the default
  `color` feature printing through bpaf's `print_message` (ADR-015), and —
  for mdma-cli's choices and shared argument types (ADR-016) — `Choice` +
  `#[derive(Choice)]` (a fieldless enum is a fixed set of words that parses,
  completes and names itself in errors), spelled `#[derive(Arg)]` with
  `#[arg(positional|long|short, metavar, complete)]` on a one-word type
  (hicli writes the bpaf chain; the type's doc comment's first paragraph is its
  help; a `Choice` inside completes via an autoref probe; keys are added when
  our analysis of consumer code shows they improve it), and `ArgHelp` + a command's `# Arguments`
  doc-comment section (a per-command help override, no parameter attributes).
  The help is a doc comment's **first paragraph** everywhere (ADR-016). `cli!`
  is a proc macro whose words are runs of touching tokens (ADR-017). And — for
  mdma-cli's validated newtypes (ADR-018) — a spelled type parsing through its
  own `FromStr`, a multi-field struct that parses from one word, parse errors
  that name the argument, and a `Choice` listing its names in its help row;
  #7 is answered by ADR-014 with no API. And — for globals and mdma-cli's
  composites (ADR-019) — `#[derive(Arg)]` on a struct with named fields, no
  spelling keys and no `#[bpaf(…)]` composes its fields, each an argument type
  exactly as a command's parameter is (no `#[arg]` on a field); `Option<T>`, in
  a parameter or a field, is `T`'s parser made optional and compiles only when
  `T` is required — everything not marked optional is required, and the derive
  marks it (`Arg::OPTIONAL`, checked by an item-level const assertion at each
  use); a field's doc comment's first paragraph overrides its type's help
  through `ArgHelp`, and the struct's doc is a section heading; a spelled option
  takes `env = "VAR"`. A single global is a spelled newtype, several are a
  composed struct, and neither needs a direct `bpaf` dependency. And — for
  mdma-cli's usage errors (ADR-021) — `App::parse` returns a `Stop`:
  `Stop::Output` is bpaf's help/version/completion untouched, `Stop::Usage` a
  `UsageError` keeping bpaf's failure as it came and hicli's additions as data
  (`command()` and `usage()`, the deepest command the parse reached and its
  usage line, recorded on a trail while bpaf parses; `suggestion()`, hicli's
  `did you mean` at the top level and in every plain group without a default,
  only where bpaf said nothing; `hints()`, the `missing = "…"` text of each
  spelled argument bpaf's "expected …" names — a spelling key, a string
  literal, recorded in a thread-local while the parser is evaluated and kept
  by the App after the parse, never a bpaf fallback, so it works in an
  alternation; refused on a switch, an optional shape and a composed or
  bpaf-mode type); its `Display` is exactly what `run`
  prints — the message, the hints, the suggestion, a blank line, the usage line
  — and a command's `Failure::Usage` is printed the same way with its own usage
  line. bpaf's prose is read in one file, `src/bpaf_text.rs`, pinned by
  `tests/bpaf_contract.rs`.
  And — for #11 and #45 (ADR-022) — a positional before an option in a command's
  parameters or a composed struct's fields is a compile error: the derive
  sets hidden `Arg::__POSITIONAL`/`__NAMED` consts and `#[command]` asserts
  each pair at item level (a hand-written or bpaf-mode type claims nothing
  and keeps the debug-build fold check); a command's lone composed parameter
  drops its heading (hidden `Arg::__parser_alone`), so its rows share
  "Available options:" with `-h, --help`.
  **The bar for a new mechanism** is our own analysis of real consumer code
  (mdma-cli, moniker, ctx): it removes redundancy, makes the code more
  expressive, or makes it more consistent. We own the experience; a consumer not
  asking for something is not evidence it is unneeded, and a consumer asking is
  not by itself a reason to build it. Every mechanism still points at concrete
  consumer code it improves.
  Deferred until that analysis justifies them: nested `args`
  groups, a default in a curried group or at the top level, spelling keys
  beyond ADR-016's five, ADR-019's `env` and ADR-021's `missing`
  (`fallback`/`default`, `some`, …),
  tuple-struct composition, `Vec<T>` of an argument type, an override for a
  composite's heading, `Option` for a curried parameter or a group's `args`,
  `#[arg(parser = …)]`, completion masks, globals-aware completion, a const
  path for `missing`, a `{command}` placeholder,
  the general #45 rule (drop a composite's heading whenever no other parameter
  has options), public ordering consts for hand-written impls.
  Rejected outright, not just deferred: `inventory`-style auto-registration,
  and `#[arg]` on a field (ADR-019).
- **No implicit `$PATH` scanning** for external subcommand discovery — allowlist by
  absolute path only. This is a trust boundary, not a convenience default.

## Workflow

For any non-trivial code change, follow the multi-agent workflow:

1. **architect** — review and design; never writes code
2. **code-minion** — implements based on architect's instructions
3. **You (orchestrator)** — delegate; do NOT implement directly

When you reach for Edit or Write on source files: stop. Spawn a code-minion instead.
Small, isolated, obviously-safe changes (config values, typos) may be done directly.
Everything else goes through the workflow.

## Tool Usage Policy

**Always prefer MCP tools over Bash.** This project inherits MCP servers from
metadev (`git-read`, `git-write`, `gh-issues`, `gh-ci`, `gh-repo`, `rust-codebase`,
`just`, `devenv`, `adr`, `ssh`, `mcp-test`) — plus any
project-specific servers declared in its `devenv.nix`. Use them first.

When no MCP covers the operation:
1. State in one sentence why you're using Bash (e.g. "no MCP tool for `git ls-remote`").
2. Consider whether the gap is worth a feature request against metadev
   (`gh_issue_create` with `repo: "johlrogge/metadev"`, `label: "enhancement"`) or the
   project's own MCP server.

When an MCP tool exists but misbehaves:
- **Do not fall back to Bash as a workaround.** File a bug and/or fix the root cause.
  A silent fallback hides the defect.

## Agents & Skills

- **architect** — reviews/designs Rust architecture; loads
  `claude/skills/architect/SKILL.md`, declared in `devenv.nix` (project context: the command model, crate layout,
  design contracts, delegation workflow). The underlying Rust reference docs live in
  `.claude/skills/rust-architect/references/` (async/tokio, error handling, lifetimes,
  patterns, testing, tooling, type-driven design, polylith, ECS, embedded) — load
  on-demand, do not read wholesale
- **code-minion** — implements what the architect specifies
- **commit** — writes commits per `.claude/skills/conventional-commits/SKILL.md`
- **helix** skill — keymap design expert (not directly relevant to a CLI-parsing
  crate, but installed as part of the standard metadev skill set)

## Verification

Before calling a change done: `just ci` green, plus whatever `docs/PLAN.md`'s
"Verification" section calls for at that stage (parser/dispatch/suggestion golden
matrix, `cargo publish --dry-run`, `examples/` CLI exercised end-to-end).
