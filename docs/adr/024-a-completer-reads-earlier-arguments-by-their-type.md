# ADR-024: A completer reads earlier arguments by their type

## Status

Accepted (2026-12-22)

Amends ADR-006 §6. Reverses CLAUDE.md's deferral of "globals-aware
completion".

## Context

A completer was `fn(&str)`: it saw the word being completed and nothing else.
`mdma --node x playlist get <TAB>` completed against the node in the
environment, not the `--node` typed before it, and could be tested only with
`set_var` (GH #13, #47). ADR-006 §6 deferred reading the globals because it
needed a stash of `G` downcast to a type the completer guesses, plus a second,
all-optional globals parser that hicli cannot synthesise.

The new fact: bpaf's `construct!` evaluates its fields in order with failfast
off. The globals, then a curried group's `args`, then a command's options and
positionals are evaluated before a later completer fires — even when an
earlier one failed. A value keyed by the `TypeId` of the argument type a
completer names needs no guess, so the lookup cannot fail: it is the value or
`None`.

## Decision

1. **A spelled `complete = f` may take `fn(&str, Option<&D>) ->
   Vec<Candidate>`**, with `D: Arg + Clone`, beside `fn(&str)`. One hidden
   trait, `__private::Complete<Marker>`, takes either shape; a function of
   neither is one `on_unimplemented` error at `f`.
2. **Every spelled and composed derived type that is `Clone` records its
   value while it parses**, in a thread-local scoped to one parse: cleared at
   the head of the App's top-level parser and after it. A spelled type records
   at the end of `parser_with_help`, so a `# Arguments` override and a
   composed field's doc record too; a composite at the end of its constructor
   and of `__parser_alone`. A type that is not `Clone` records nothing,
   through an autoref probe, and still compiles.
3. **`D` is `None`** when it was left out, failed to parse, or comes after the
   word being completed.
4. **Two primitives back the derive**, `remember(parser)` and
   `earlier(|d: Option<&D>| …)`, and serve hand-written `Arg` impls.
5. **Not done:** recording in bpaf mode (`#[derive(Bpaf, Arg)]`); several
   dependencies in one completer; a completion context built by `mk_ctx`.

## Consequences

- Completion that depends on a global is tested in-process, with the global
  given in `cli!`, not with `set_var`.
- The last write wins when a type parses twice in one parse.
- A value recorded in a bpaf branch that was later abandoned can be read.
  Accepted, as for ADR-021's hints: the completer still answers, and a wrong
  guess costs one TAB.
- `complete = f` naming a generic function may no longer infer its type
  arguments, since `f` is now matched against two shapes. A breaking change:
  give the completer a concrete signature.
- Recording costs a clone. Every `Clone` derived type clones its value each
  time it parses — on every parse, a run included, not only when completing;
  a composite's fields are cloned twice, as themselves and inside the
  composite. The clones live until the parse ends. The opt-out is not
  deriving `Clone`.
- Values are held as `Rc<dyn Any>` and cloned out before a completer runs,
  and a replaced or forgotten value is dropped after the record is released:
  nothing is borrowed while user code runs, so a completer may parse.
- An App's parser mounted as a command of another App is part of the outer
  parse: only the outermost evaluation starts with nothing recorded (a depth
  count beside the record), so the inner completers see the outer globals. An
  App parsed or completed from inside a completer is a parse of its own: it
  sets the outer values aside and gives them back.
