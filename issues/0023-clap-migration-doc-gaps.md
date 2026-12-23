---
status: open
---

# Docs gaps found by ctx's move from clap

From ctx (Ludwig question 634), the second adopter, moving from clap to 0.10.0. Docs only:

- QUICKREF §1 still says `hicli = "0.9"`; README says `"0.10"`. Make them agree, and check other version strings in the docs and site.
- QUICKREF §12 (clap to hicli) doesn't say what wrappers and scripts depend on: there is no `help` subcommand (`--help` only), the version is at the top level only (no `propagate_version`; `cmd --version` is a usage error), and the exact `--version` output (bpaf's `Version: X`, not clap's `bin X`). Verify each against a test, then add rows or lines.
- `Shell` is `#[non_exhaustive]`, so a `match` mapping it to per-shell code needs a wildcard arm. Say in `Shell`'s docs and §9 that a consumer who wants an exhaustive match writes its own `Choice` enum and converts with `From` into `Shell` for `completion_script` (ctx does this); the plain case stays the newtype over `Shell`.
- For a binary-only crate, `tests/` can't reach `app()` or `cli_test!` uses of it: integration tests need a library target. Say so in §10 (put the tree in `src/lib.rs`, or test in `#[cfg(test)]` modules of the binary).
- A gotcha (ctx, Ludwig message 645): a `#[command] fn shell` in a file that also has `use crate::shell` (a module) forced ctx to full paths. Find out which of the generated items clashes (the handle, or the function itself in the value namespace), then add a line to QUICKREF §11 with the way out.
