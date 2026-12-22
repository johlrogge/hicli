---
status: open
---

# Inject environment variables into in-process parsing

GitHub #46, fits 0.10. `env = "VAR"` reads the real process environment, so tests use `set_var` and race each other (seen in mdma-cli). Done: the in-process test API takes an env map that the env fallback and its help line read. Before building: our own analysis of the consumer code it improves (CLAUDE.md, "the bar for a new mechanism"); a request alone is not the reason.
