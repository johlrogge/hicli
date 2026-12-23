# ADR-023: A run's output is a value before it is printed

## Status

Accepted (2026-12-22)

Amends ADR-003 and ADR-015 §5.

## Context

ADR-003 rejected capturing `run_with_args`' output as surface bought for one
string. ADR-021 §6 since made `run` compose text no seam returns: a command's
`Failure::Usage` with its command's usage line, a `mk_ctx` failure, the
`Error: ` framing. hicli's own test of it reaches private `fold()`; a consumer
cannot assert it at all (playr's `archive empty`).

## Decision

A run ends in a private `Ending`: nothing, stdout or stderr, plus a code.
`run_with_args` prints it through `print_message` (ADR-015, unchanged).
`App::run_captured` returns it as `Captured { code(), stdout(), stderr() }`,
monochrome — byte for byte what `run` prints to a pipe, since bpaf's
monochrome renders at `help::WIDTH`. `print_message`'s framing is mirrored in
`src/bpaf_text.rs`. A command's own output is not captured: the context owns
its writer (QUICKREF §10).

## Amendment (2026-12-23, #22)

A command's or a context's `Failure` is rendered at `help::UNWRAPPED`, not
`help::WIDTH`: its message is printed as written, never wrapped, in `run` and
in `run_captured`. It still goes through `print_message`, so `Error: ` and a
`Failure::Usage`'s usage line keep their colour, and a message under 100
columns prints byte for byte as before. bpaf's usage errors and help still
render at `help::WIDTH`.

## Rejected

Writer parameters (bpaf's coloured renderer is crate-private); redirecting the
process's streams (global, races tests); capturing a command's `println!`.
