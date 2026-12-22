# Roadmap

## Current milestone

Not chosen yet; the operator decides. The product-owner's recommendation after
0.10: ctx adopts hicli (local issue 3), the second adopter, whose findings
decide which of the mdma-cli nice-to-haves earn a mechanism. hicli's adopters are mdma-cli and ctx;
moniker was a proof of concept for hicli's model and is not a milestone or a
dependency of this repo (`docs/sketches/moniker.rs` stays as an illustration
of a full tree). Full design is in `docs/PLAN.md`.

## Releases for mdma-cli

The mdma-cli evaluation (2026-11-03) filed issues #1–#18 against hicli as a clap
replacement. The essentials are split across these releases:

- **0.1.0:** help metadata and examples (#2, #9: ADR-008), completion scripts
  (#12: ADR-009), values starting with `-` (#5; since 0.4 the glued `--added=-7` only, #29), and the
  release itself (#3).
- **0.2.0:** group-level arguments (#1) and a group's default command (#4),
  designed together (ADR-011: they reshape the group node), plus `?` on
  application errors (#6, ADR-012).
- **0.3.0:** what the user sees in help and errors: usage lines name the
  binary with no trailing space (#21, #28, ADR-013), a group's bare default and
  a curried value on group help pages (#19, #20), and the missing-command
  error after a curried value (#27). The promo site ships with it.
- **0.4.0:** coloured help and errors through bpaf's `print_message`, with
  `Error: ` on parse errors and command failures (#31, ADR-015); only the glued
  `--added=-7` for values starting with `-` (#29); long usage lines wrap
  between items (#30, ADR-013 §4, a workaround for bpaf#471).
- **0.5.0:** choice values and one-value argument types spelled by hicli
  (#8, #23, ADR-016): `#[derive(Choice)]` (`Shell` is one), a spelled
  `#[derive(Arg)]` with `#[arg(positional | long | short, metavar, complete)]`
  whose type doc is its help and whose Choice completes on its own, a command's
  `# Arguments` section overriding a help row through `ArgHelp`, and one help
  rule (the first paragraph) everywhere; plus `cli!` words split at whitespace
  only (#22, ADR-017).
- **0.6.0:** from our analysis of
  mdma-cli's code (ADR-018): a spelled type parses through its own `FromStr`
  first, a struct with several fields may be spelled when it implements
  `FromStr`, spelled parse errors name the argument (#26 for spelled types; types
  bpaf spells still wait on bpaf, and the maintainer files that upstream), and a
  `Choice` lists its names in its help row; a lazy context with no new API
  answers #7 (ADR-014).
- **0.7.0:** from our analysis of mdma-cli's composites and the last
  `#[derive(Bpaf)]` a user needed, globals (ADR-019): `#[derive(Arg)]` composes a
  struct of argument types (a field's doc overrides its type's help, the struct's
  doc is its heading), `Option<T>` means "T, if given" in parameters and fields
  (guarded at compile time by `Arg::OPTIONAL`), `env = "VAR"` on spelled options
  with errors that name the variable, and globals as a spelled newtype or a composed
  struct with no `bpaf` dependency; plus `QUICKREF.md` (also `hicli::quick_reference`).
- **0.8.0:** clap's subtree `global = true` (ADR-020): an options-only
  `#[group(args = T)]` is the group's options, accepted anywhere after the group's
  name, with its commands under `Commands taking [..]:` and errors that name the
  group; plus docs on the honest trade-offs of coming from clap and on the newtype
  making illegal states unrepresentable.
- **0.8.1:** usage lines spell a both-named option or switch by its long name
  (#45), an empty option value names its flag once (#32), an empty `env`
  variable counts as unset (#40), and QUICKREF answers #36 and #42.
- **0.9.0, "errors that answer themselves":** `App::parse` returns a structured
  `Stop`/`UsageError` (#34, ADR-021), every usage error ends with the reached
  command's usage line, did-you-mean at every level (#15), `missing = "…"` hints
  (#35), the compile-time positionals-last check (#11, ADR-022), and a lone
  composed parameter drops its heading (#45, part 1).
- **0.10.0, testing (ADR-023):** `App::run_captured`/`Captured` (#14), a
  command tested against a fake backend through the context (#43), `env`
  options tested without `set_var`, docs only (#46), and the plan as a
  mikado-test spec (#44, `docs/PLANNING.md`).
- **Unscheduled:** owned command names (#10) and the nice-to-haves #16–#18.
  Globals-aware completion (#13, #47) is done: a completer reads earlier
  arguments by their type (ADR-024).

## Backlog

<!-- Upcoming work, roughly prioritised. Refine against docs/PLAN.md as it lands. -->

- Adopters: mdma-cli, ctx
- Verify `#[group] pub mod x;` under rust-analyzer (manual editor check) — the
  ADR-010 spike confirmed `rustc`'s behaviour only
- Deferred until our analysis of consumer code justifies it: richer `ArgSchema` for externals, opt-in
  `--dump-command-manifest` handshake, per-binary hash pin, auto-registration
  sugar
- Deferred until our analysis of consumer code justifies it (ADR-006, ADR-019):
  completion masks on the shell shorthands (`complete = files("*.toml")`);
  from ADR-019, `fallback`/`default` and `some` as
  spelling keys, `Vec<T>` of an argument type, tuple-struct composition, a
  composite's heading override, and `Option` for a curried parameter or a group's
  `args`

## Done

<!-- Completed milestones -->

- 0.10.0, testing (ADR-023, 2026-12-22, #14 #43 #44 #46): `App::run_captured`
  returns a run's code, stdout and stderr as values; QUICKREF shows a command
  tested against a fake backend and an `env` option tested without `set_var`;
  `tests/spec.rs` is the release's plan as a mikado-test specification.
- 0.9.0, errors that answer themselves (ADR-021, ADR-022, 2026-12-05, #11 #15
  #34 #35 #45): a structured `Stop`/`UsageError` from `App::parse`, a usage line
  on every usage error, did-you-mean in every group, `missing = "…"` hints,
  positional-before-option as a compile error, no heading for a lone composed
  parameter

- 0.8.1, usage and empty values (2026-12-05, #32 #36 #40 #42 #45): usage lines
  spell both-named options long (`[--sort=FIELD]`, `[--descending]`), an empty
  option value names its flag once, an empty `env` variable is unset

- 0.8.0, a group can take options (ADR-020, 2026-12-04): an options-only
  `#[group(args = T)]` as clap's per-subcommand `global = true`, with its own help
  heading and group-naming errors; no new API

- 0.7.0, a struct of arguments is composed (ADR-019, 2026-11-12): composed
  `#[derive(Arg)]` structs with field-doc overrides and a heading, `Option<T>` as
  "T, if given" guarded by `Arg::OPTIONAL`, `env = "VAR"`, globals without `bpaf`
  (playr no longer depends on it), and `QUICKREF.md`; breaking changes in the
  README's "Upgrading from 0.6"

- 0.6.0, spelled types parse themselves (ADR-018, ADR-014, 2026-11-09, #7, #26 in
  part): a spelled type's own `FromStr` first, multi-field `FromStr` structs,
  argument-named parse errors, a `Choice`'s names in its help row, length-scaled
  typo suggestions, and the lazy-context recipe; validated by a trial migration
  of mdma-cli that deleted its `impl_arg!` and local `Choice`
- 0.5.0, spelled argument types (ADR-016, ADR-017, 2026-11-06, #8 #22 #23):
  `#[derive(Choice)]`, a spelled `#[derive(Arg)]` whose type doc is its help,
  `# Arguments` overrides through `ArgHelp`, the first-paragraph help rule, and
  `cli!` words split at whitespace
- 0.4.0, colour and wrapping (ADR-015, 2026-11-05, #29 #30 #31): a default
  `color` feature, `Error: ` on parse errors and command failures, long usage
  lines wrapped between items
- 0.3.0, help and errors (ADR-013, 2026-11-05, #19 #20 #21 #27 #28):
  `App::bin_name`, hicli-rendered usage lines, bare defaults and curried values
  on group help pages, a named missing curried command; plus the promo site
- `?` on application errors (ADR-012, 2026-11-04, #6): a command returns its
  own `Result<_, E>` for any `E: Into<Failure>` (std errors, anyhow, eyre,
  `String`), the source chain rendered `outer: mid: root`
- Curried groups and a group's default command (ADR-011, 2026-11-04, #1, #4):
  `#[group(args = T)]`, `#[group(curried = T)]`, `#[command(curried)]`,
  `#[command(default)]`
- 0.1.0 released and published to crates.io (2026-11-03): help metadata and
  examples footer (ADR-008), completion scripts (ADR-009), file groups
  (ADR-010)

- File groups are `#[group] pub mod x;` (ADR-010, 2026-11-03): `group_mod!`
  removed before 0.1.0, MSRV 1.99
- Project scaffolding (`cargo init --lib`, devenv toolchain, docs skeleton)
- Core command model proven (2026-09-11): a trait for the parsed command, plus
  `Exit`/`App`/then-`Group`, composed a `bpaf` command tree with no central
  dispatch `match`; exit codes remapped (usage 2, help 0, runtime 1). Superseded
  by ADR-004 (below): `Group` as a separate builder type is gone, and the parsed
  node — now `Invocation<Ctx>` (ADR-007) — is a struct, not a trait.
- In-process testability: `App::parse`/`into_parser`, `cli!` and `cli_test!`
  macros, L1/L2 test matrix in `tests/cli.rs`
- Git-style external subcommands (`ExternalCommand`), allowlisted by absolute
  path, no `$PATH` scan
- Typo suggestions: `bpaf` built-ins plus a Levenshtein gap-closer over the
  command registry
- Publish readiness baseline: metadata, dual license, `cargo publish --dry-run`
  green
- v1 hardening (2026-09-11): mandatory help text on every then-`leaf`/`group`
  (now every `Command`), in-process external-subcommand tests (nothing spawned),
  suggestion scoped to the command position over the top-level registry, an
  in-process completion test, and accurate "deltas from clap" docs
- `Exit::Code` (2026-09-11): a command — notably an external one — carries a
  specific exit code back as a value; `std::process::exit` is gone from the
  library, `Exit::message()` is `Option<&str>`, and signal deaths report
  `128 + N` on Unix (ADR-003). `Exit` itself is superseded by ADR-004's
  `Success`/`Failure` split (below); the "code is a value, never `process::exit`"
  substance carries forward unchanged.
- `App::run_with_args` run-level test seam (2026-09-11): `App::run` delegates to
  it, so the last public method without coverage — exit-code remap end to end,
  the suggestion gap-closer path, `mk_ctx` failure, dispatch and
  `Exit::Code` propagation — is asserted in-process.
- **Function-first commands (2026-09-16, ADR-004):** a subcommand is a documented
  function, not a struct implementing a trait plus a registration line. Landed
  in five steps: (1) `Success`/`Failure`/`IntoOutcome` (`src/outcome.rs`)
  replace `Exit`, closing the `Code(0)`→`1` wart structurally — a success code
  now lives on the success side; (2) the parsed command (`Invocation<Ctx>` since
  ADR-007) becomes a struct, not a trait, carrying `name()`/`path()`/`run()`, and
  `Command<Ctx>` unifies what used to be `Group`/leaf into one node type, built
  via `command`/`group`/`external` (`src/command.rs`, `src/invocation.rs`);
  (3) a new exact-pinned `hicli-macros`
  proc-macro crate ships `#[command]`, turning one documented function into a
  `Command` handle plus its body module, reading the ident for the name, the
  doc comment for mandatory help (ADR-001, now enforced by the compiler), and
  each owned parameter's type for its `#[derive(Bpaf)]` constructor; (4)
  `group!`/`commands!`/`app!` declarative macros (`src/macros.rs`) declare the
  tree — a child is a child because it appears in its parent's list, no
  registration call; (5) a `trybuild` UI suite covers `#[command]`'s compile-time
  rejections (missing doc comment, two context parameters, `&mut` context, a
  `self` receiver, generics/lifetimes, non-path/pattern parameters). `App::run`
  now returns `std::process::ExitCode`; `run_with_args`/`exit_code_for` stay
  `u8`. See `docs/adr/004-function-first-verbs.md`.
- **Commands are the function; groups are modules (2026-09-17, ADR-005):** the
  list-form `group! { ctx: Ctx; event: [a, b] }` and the `mod create { run }`
  expansion are gone. Landed in three steps: (1) `#[command]` leaves the annotated
  function verbatim and adds a hidden sibling handle, `__hicli_<ident>()`,
  always `pub` and `#[doc(hidden)]`; `commands!` becomes a proc macro that
  rewrites a bare path's last segment into a handle call (`create` →
  `__hicli_create()`, `a::b` → `a::__hicli_b()`), anything else passing
  through `IntoCommand::into_command`; `app!` forwards its list as `$($c:tt)*`
  so the bare-path distinction survives the forward; (2) `#[group]` on an
  inline module discovers its `#[command]`/`#[group]` children by source order —
  a child is a child because it is in the module — derives its `Ctx` from
  `#[group(ctx = T)]` or the first `&T` among the children, and rejects a
  missing/blank doc comment and an empty group at compile time
  (`macros/src/{shared,discover,ctx,group}.rs`; `tests/groups.rs`, 16 cases);
  (3) `group_mod!` gives file modules the same group, reading the declaring
  file's own path (`Span::local_file()`, MSRV 1.88) and resolving `mod x;`
  declarations against the Reference's mod-rs/non-mod-rs rules
  (`macros/src/{fs,resolve}.rs`), then emitting `#[path]` so rustc reads
  exactly the bytes the macro read (`tests/group_files.rs` + fixtures, 11
  cases). `src/macro_support.rs` and `__group_fn!` are deleted; the dash rule
  and the doc-comment split now exist once, in the proc-macro crate. 22
  `trybuild` cases across both attributes and `group_mod!`. Named `group_mod!`
  rather than `group!` because a `#[proc_macro]` and a
  `#[proc_macro_attribute]` cannot share a name in one crate (confirmed by
  spike); it becomes an alias for `#[group] pub mod x;` once the toolchain pin
  reaches Rust 1.99. See `docs/adr/005-verbs-are-the-function.md`.
- **An argument is a type (2026-09-23, ADR-006):** the snake_case-constructor
  rule moves out of `#[command]` and into `#[derive(Arg)]`, where it becomes one
  line of one impl instead of a call synthesised at every command. `src/arg.rs`
  ships `Arg` (`fn parser() -> impl Parser<Self>`, with
  `#[diagnostic::on_unimplemented]` notes — hicli ships no impls, so a
  primitive in a command's signature is a compile error that teaches the newtype
  pattern), `Candidate` (`= (String, Option<String>)`), and
  `complete_with`/`complete_files`/`complete_dirs`. `macros/src/arg.rs` adds
  `#[derive(Arg)]`, spanned at the type's ident, with
  `#[arg(complete = fn | files | dirs)]` attaching a completer to the type
  once so every command taking it inherits completion for free; a completer on a
  multi-field struct or an enum is a compile error (it cannot tell which field
  is mid-word). `#[command]`'s expansion binds `<T as Arg>::parser()` to a local
  per owned parameter before `construct!`, rather than a synthesised name
  call. `App::complete(args) -> Vec<String>` is the completion-level test
  seam, pinned at bpaf's protocol revision 1 — revision 2 through `run_inner`
  terminates the process, a hazard confirmed by spike and outside hicli's
  control. Verified against bpaf 0.9.28: bpaf passes a completer's output
  through unfiltered (the completer filters), and a completer only fires for a
  value that already parses from a partial word (a `u64` newtype never sees
  the empty word). See `docs/adr/006-an-argument-is-a-type.md`.
- **hicli, and `#[command]` (2026-09-23, ADR-007):** the crate is renamed
  `verbandi` → `hicli` (`hicli-macros`; both names verified free on crates.io),
  and the vocabulary named after the old crate with it: `#[verb]` → `#[command]`,
  `Verb<Ctx>` → `Invocation<Ctx>`, `VerbResult` → `Outcome`, `ExternalVerb` →
  `ExternalCommand`, `verb_test!` → `cli_test!`, handle prefix `__hicli_`. No
  behaviour changes; every recorded diagnostic re-blessed and read; prose drops
  "verb" outside ADR-001…006. `VISION.md` refined the same day: "CLI-enable your
  code", hi-fi → hi-cli. Outside the commit, still the owner's: the GitHub repo
  rename (the `repository` URLs already point at `johlrogge/hicli`), the local
  directory, and moving `~/.metadev/projects/verbandi/` → `hicli/` (moot since
  hicli left metadev). See `docs/adr/007-hicli-and-the-command-attribute.md`.
