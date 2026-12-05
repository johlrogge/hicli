# ADR-021: A parse stops with what it knows

## Status

Accepted (2026-12-05)

Supersedes ADR-002's scope rule (top-level names only) and its consequence
that `App::parse` returns bpaf's `ParseFailure` untouched. Amends ADR-013:
the usage line also follows a usage error. Adds `missing` to ADR-016's
spelling keys (§4).

## Context

mdma-cli (#34, #15, #35) showed three gaps in a usage error. (1) It does
not show what the failing command takes; mdma re-parsed with `--help` and
cut out the Usage paragraph. (2) The "did you mean" safety net covered the
top level only; bpaf answers nested typos by a different, looser rule that
never answers short words. (3) A spelled argument cannot say what to do
when it is missing; `fallback_with` hides the other branches of an
alternation. None of it was assertable: `App::parse` returned bpaf's
failure and only `App::run` added the hint. bpaf's error type (`Message`)
is private, so extending its failure means rewriting its prose.

## Decision

1. **`App::parse` returns `Result<(G, Invocation<Ctx>), Stop>`.**
   `Stop::Usage(UsageError)` is a usage error (exit 2);
   `Stop::Output(ParseFailure)` is bpaf's help, version or completion
   (exit 0), untouched. `UsageError` keeps bpaf's failure as it came
   (`into_bpaf`, `as_bpaf`) and hicli's additions as data: `hints()`,
   `suggestion()`, `command()` (the path of the deepest command reached)
   and `usage()` (its usage line). Its `Display` is exactly what `App::run`
   prints, minus `Error: ` and colour: bpaf's message, one line per hint,
   the `did you mean` line, a blank line, the usage line. `run` prints
   through it. It does not implement `std::error::Error`, so `?` cannot
   turn it into a runtime failure. `App::into_parser` stays raw bpaf.
2. **The trail.** Every mounted node records itself when its word matches,
   through a hidden `pure` marker at the front of its inner parser; its
   usage line is captured when built. The deepest node reached is the
   error's `command` and `usage`. Nothing re-scans argv.
3. **Suggestions at every command position**, only when bpaf gave none:
   the root keeps ADR-002's argv pass; a plain group without a default
   records the word after its name and answers it by ADR-002's amended rule
   over its listed children (an exact alias or hidden name gets none).
   Curried and options groups write their own messages (#27, ADR-020); a
   group with a default reads the word as the default's (ADR-011).
4. **`missing = "…"`** on a spelled `#[derive(Arg)]` (positional, `long`,
   `short`; a string literal) is a hint for when that argument is among
   bpaf's expected items — in an alternation, each named branch's. The
   parser records `(item, hint)` in a thread-local while it is evaluated;
   `App::parse`/`run_with_args` clear it before the parse and read it
   after. Never a bpaf fallback. Refused on a switch, an optional shape, a
   composed or bpaf-mode type. No `{command}` placeholder. The item is
   computed by the derive with bpaf's own rules: a positional's metavar,
   `--long=META` (the long name wins over a short one), `-s=META`; a
   metavar that is not all uppercase, digits, `-` and `_` is written
   `<META>`, as bpaf writes it.
5. **bpaf's prose is read in one place**, `src/bpaf_text.rs`: whether bpaf
   already suggested, and whether an "expected" sentence names an item.
   Its wording assumptions are pinned in `tests/bpaf_contract.rs`.
6. A command's `Failure::Usage` is printed by `run` as a `UsageError` of
   the leaf it ran: its message, a blank line, the leaf's usage line.

## Why

Data, not text: each fact is assertable and renderable on its own, and
nothing is spliced into an upstream string. The trail lets bpaf decide which
command is meant (ADR-002 rejected a parallel resolver). Hints added after
the parse are the only form that survives bpaf's alternation merge.

## Alternatives considered

- Merge hicli's lines into bpaf's `Doc` and keep returning `ParseFailure`
  (the first draft): additions become text inside bpaf's string, only
  testable by string matching.
- `App::usage_for(args)`, an opt-in hook: re-derives what hicli knows; a
  toggle nobody needs off.
- A bpaf `fallback_with` for `missing`: breaks alternations.
- Registering hints when parsers are constructed: handles build parsers at
  registration, outside any bounded window.
- Rewriting bpaf's nested suggestions to hicli's rule: needs parsing bpaf's
  prose to replace it; hicli only appends where bpaf said nothing.

## Consequences

- Breaking: `App::parse`'s error type; `exit_code_for(&e)` on it becomes
  `e.exit_code()`; exact `unwrap_stderr()` strings gain the appended lines.
- A hint belongs to the App: a type's parser run alone shows bpaf's message.
- A mistyped word before the command word shows the command's usage line
  (bpaf runs the subcommand before rejecting leftovers; no position).
- bpaf names at most two expected items; a third branch's hint is not shown.
- A group's default command adds no marker of its own (it answers to no
  word), so a failure inside it — and its `Failure::Usage` — shows the
  group's usage line. A `Failure::Usage` from `mk_ctx`, before any command
  ran, is printed as before, without a usage line.
- Each limit above is an entry in PLAN.md's "Signals: outgrowing bpaf".
