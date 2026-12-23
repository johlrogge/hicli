---
status: open
---

# `Debug` for `Invocation`, `exit_code()` on `UsageError`

From ctx (Ludwig message 645), testing its parse after moving from clap: "Invocation has no Debug/unwrap-style accessor for tests, and UsageError has no exit_code() (had to write Stop::Usage(e).exit_code())."

`App::parse(..)` returns `Result<Invocation<Ctx>, Stop>`, so `.unwrap()` and `.unwrap_err()` on it need `Invocation: Debug`, which it isn't (it holds a boxed closure). The usage code of a `UsageError` is always 2 but only `Stop` says so.

Done: `impl<Ctx> Debug for Invocation<Ctx>`, printing its path (no bound on `Ctx`); `UsageError::exit_code()` returning 2, documented as what `Stop::exit_code` gives for it; a test of each; CHANGELOG. Additive. Look at ctx's helpers (ask ctx for them) before deciding on anything more than these two.
