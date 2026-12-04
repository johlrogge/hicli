# ADR-020: A group's options are an options-only #[group(args = T)]

## Status

Accepted (2026-11-12)

Amends ADR-011 (help heading and missing-command messages when `T` has no
positional).

## Context

- **clap's subtree `global = true`.** An option declared `global = true` on a
  subcommand is accepted by that subcommand and every command beneath it, in
  any position after the subcommand's name. A clap user moving to hicli looks
  for the same: options that belong to a group, not to the whole CLI.
- **No consumer needs it yet, but the shape already parses.** The design study
  found no such case in mdma-cli, moniker or ctx. `#[group(args = T)]`
  (ADR-011), though, already parses a `T` that is a composed struct of options
  (ADR-019): its curried commands receive it as their first parameter, and
  `#[group(curried = T)]` passes it down to nested groups.
- **bpaf facts** (0.9.28), which make that work:
  - named items are searched across the whole scope (`args.rs:654-694`);
  - a command narrows the scope to the words after it (`params.rs:447-449`);
  - `construct!` evaluates its fields in order (`lib.rs:450-458`).

  So `T` is accepted anywhere after the group's name, at any depth beneath
  it, and never before it.
- **What was wrong is the wording.** ADR-011 names `T` as a value: the bound
  commands are listed under `Commands for <METAVAR>:`, and a missing command
  is reported after the value, which for options is whatever word the
  recorder saw first (``expected a command after `--depth`: …``).

## Decision

1. **Officially supported.** A `#[group(args = T)]` whose `T` has no
   positional is the group's options. Its commands receive them as
   `#[command(curried)]` first parameters; a nested `#[group(curried = T)]`
   passes them on.
2. **Accepted anywhere after the group's name, never before it.**
   `library --dry-run sync`, `library sync --dry-run` and
   `library --dry-run track delete abc` all parse. Before the group's name,
   the options are not in scope.
3. **Detected from `T`'s usage fragment**, the one `mount_curried` already
   renders for help: `T` is options-only when no metavar in it is anything
   but an option's value (one right after `=`). `[--dry-run] [--depth=N]` is
   options-only; `SOURCE-NAME` and `[--port=PORT] SOURCE` are not.
4. **The heading and the four messages.** The bound commands are listed under
   `Commands taking <T's usage>:`. When no bound command matches, with `w` the
   first word left once `T` has taken its options:

   | Condition | Message |
   |---|---|
   | `w` is absent or dashed | ``expected a command after `{group}`: {listed}`` (no commands listed: ``expected a command after `{group}`, pass `--help` for usage information``) |
   | `w` is a fixed sibling's spelling | ``` `{group} {w}` does not accept `{T's usage}` ``` |
   | `w` is a typo of a listed command | ``no such command after `{group}`: `{w}`, did you mean `{near}`?`` |
   | otherwise | ``no such command after `{group}`: `{w}`, expected {listed}`` (no commands listed: without `, expected …`) |

   `listed` is the fixed commands' names, then the bound ones', hidden ones
   left out. A fixed sibling's spelling includes its aliases and hidden ones.
5. **Fixed siblings are excluded.** A fixed command takes no `T`.
   `library list --dry-run` is bpaf's error
   (``"`--dry-run` is not expected in this context"``);
   `library --dry-run list` is hicli's
   (``"`library list` does not accept `[--dry-run] [--depth=N]`"``).
6. **Shadowing is documented, not detected.** `T` is parsed before its
   commands, so a command's option spelled like one of `T`'s never receives
   it: `T` takes it wherever it is. The same holds for top-level globals.

A `T` with a positional is unchanged, byte for byte: its heading, its parser
and its messages.

## Why

- **clap's subtree `global = true` has a spelling**, with no new mechanism:
  the group's options are one composed struct, documented once, and a
  command says it takes them in its signature.
- **The errors name what the user typed.** A group of options has no value
  to blame, so the group is named.

## Alternatives considered

- **A per-group `mk_ctx`.** Rejected: it splits the context type, and hides
  which commands depend on the options.
- **Injecting a parameter by its type.** Rejected: it needs either type
  matching by syntax in the macro, or a runtime downcast.
- **A parameter attribute.** Rejected outright (ADR-004; ADR-019 for fields).
- **Detection through bpaf's `Parser::meta()` / `Meta`.** Rejected: it is
  `#[doc(hidden)]`, documented as not part of the public API, and `Item` is
  not exported.
- **An `Arg::POSITIONAL` const.** Rejected: a `#[derive(Bpaf)]` type cannot
  set it, since the derive does not know its spelling.

## Consequences

- The costs: every command that receives the options is
  `#[command(curried)]` with `T` as its first parameter, and no option of `T`
  is accepted before the group's name.
- A `T` with a positional is unchanged; so are every existing test and
  every trybuild snapshot. No macro changes, and no new public API.
- The heading and the four messages are new wording for options-only `T`
  only, pinned by `tests/group_options.rs`.
- Relies on bpaf 0.9.28 behaviour, pinned by the same tests: named items
  found anywhere in scope, a command narrowing it, `construct!`'s order, and
  bpaf's ``"`--dry-run` is not expected in this context"``.
