---
status: open
---

# Declare arguments that exclude or require each other

GitHub #48 and #52. mdma-cli hand-writes each conflict (`--list` vs `--take`, `[--latest | VERSION]`) as a runtime `Failure::usage`, and usage lines can't show the exclusivity. Done: a declared form, enforced as a usage error with one wording, shown in usage. Before building: our own analysis of the consumer code it improves (CLAUDE.md, "the bar for a new mechanism"); a request alone is not the reason.
