---
status: open
---

# Capture hicli's own stdout/stderr in run-level tests

GitHub #14, planned for 0.10. `run_with_args` writes help and errors to the real streams, so end-to-end tests need a process. Done: an in-process way to run and capture hicli's output (e.g. `run_captured`), plus the Ctx-owns-the-writer pattern for command output. Before building: our own analysis of the consumer code it improves (CLAUDE.md, "the bar for a new mechanism"); a request alone is not the reason.
