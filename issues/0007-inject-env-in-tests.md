---
status: done
---

# Inject environment variables into in-process parsing

GitHub #46, fits 0.10. `env = "VAR"` reads the real process environment, so tests use `set_var` and race each other (seen in mdma-cli). Done: the in-process test API takes an env map that the env fallback and its help line read. Before building: our own analysis of the consumer code it improves (CLAUDE.md, "the bar for a new mechanism"); a request alone is not the reason.

Closed with documentation only, no runtime change (the operator, Ludwig 405). bpaf reads `std::env::var_os` itself, when it parses and when it renders help, so an injected map would mean hicli taking over bpaf's env fallback, its `[env:VAR …]` help line and its missing-variable message, while a `#[derive(Bpaf)]` or hand-written `.env()` would still read the real process. What a consumer's test needs is race-free already: the value is typed as the flag, the wiring shows as `[env:VAR: N/A]` in `--help` while the variable is unset, and hicli's precedence and `Option` semantics are tested by hicli in `tests/arg_env.rs` and `tests/arg_env_empty.rs`, each alone in its binary. The docs are QUICKREF §10, "An `env` option, without `set_var`"; bpaf's two help-line forms are pinned in `tests/bpaf_contract.rs` (V-S1) and `tests/bpaf_contract_env.rs`.
