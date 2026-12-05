# ADR-022: `#[command]` reads what its argument types tell it, at compile time

## Status

Accepted (2026-12-05)

Amends ADR-006 and ADR-019 (hidden items on `Arg`).

## Context

bpaf requires every positional item of a product to come after every option
item, and checks it only when help renders — a panic (#11; hicli renders help
once at fold time in debug builds). With ~45 commands it is an easy mistake.
`#[command]` cannot see inside an argument type, and bpaf's `Meta` is not
public API. Separately (#45), a composed struct's doc heading, when it is a
command's only parameter, collects every row while bpaf leaves `-h, --help`
alone under "Available options:"; bpaf renders its help flags apart from any
section, so hicli cannot move them.

## Decision

1. `Arg` gains three hidden, defaulted items: `const __POSITIONAL: bool`
   (its parser has a positional item), `const __NAMED: bool` (it has an
   option or flag item), both `false` by default, and
   `fn __parser_alone() -> impl Parser<Self>` defaulting to `parser()`.
   `false` means "no claim": a hand-written or bpaf-mode impl is never
   flagged and keeps the debug-build check at fold time.
2. Spelled `#[derive(Arg)]` sets `__POSITIONAL` for `positional`,
   `__NAMED` for `long`/`short`. A composed struct ORs its fields' and
   asserts its own field order.
3. `#[command]` emits one item-level `const` assertion per pair of parsed
   parameters (`Option` stripped, the curried parameter excluded): a
   parameter claiming a positional before one claiming an option is a
   compile error naming both and saying which to move. For
   `fn create(name: Name, force: Force, ctx: &Ctx)`:

   ```text
   error[E0080]: evaluation panicked: `force: Force` is an option, but it comes
   after `name: Name`, which takes a positional: bpaf reads a command's options
   before its positionals, so move `force` before `name`
   ```

   pointing at `Force`. A composed struct's field assertion reads the same,
   with "field" before each name.
4. A command whose only parsed parameter is a composed struct (with no
   `# Arguments` entry) calls `__parser_alone()`, which the composed derive
   writes without the heading: its rows and `-h, --help` share "Available
   options:". Globals and ADR-020 group options keep their heading.

## Why

Compile-time over runtime, and no new consumer-facing surface: the facts
come from the derive that already knows them.

## Alternatives considered

- `hicli::testing::assert_tree_valid(app())`: the debug fold check already
  fails every test that builds the app; a helper adds nothing.
- Public `POSITIONAL`/`NAMED` for hand-written impls to opt in: no consumer
  code needs it yet.
- Warning when a lone composed heading would orphan `-h`: no stable
  proc-macro warnings, and it hands the fix back to the consumer.
- The general #45 rule (drop the heading whenever no other parameter has
  options): needs a three-state "unknown" for hand-written types; deferred.

## Consequences

- One-parameter expansions change text (`__parser_alone`).
- A lone composed parameter whose field is a headed composite now shows the
  inner heading (bpaf used to flatten it).
- A composed parameter beside a positional parameter still leaves `-h`
  alone under "Available options:".
- The debug-build `--help` render at fold time stays, as the backstop for
  hand-written and bpaf-mode types, which claim nothing.
