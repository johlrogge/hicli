---
status: done
---

# Plan 0.10 with mikado-test

Was "Decide whether to specify hicli with mikado-test" (GitHub #44). The operator decided (Ludwig, 2026-12-22) that every Rust repo plans with mikado-test and tests its plan with it; `docs/PLANNING.md` says how hicli does. Done: `tests/spec.rs` holds 0.10's goal tree (the testing themes of 5, 6 and 7 as goals, real claims for the built themes, a todo leaf for 9), `just spec` runs it, and its report names what to work on next. The plan gets the operator's OK before it lands.

The plan landed with the operator's OK (Ludwig 421): `tests/spec.rs`, run by `just spec` and `just test`.
