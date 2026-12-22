---
status: open
---

# Comma-separated list values with per-item completion

GitHub #38 and #53. `--fields=a,b` and `--skip a,b` of a `Choice` need hand-written `FromStr`; errors don't name the bad item and completion sees the whole word. Done: a list type that parses, names the bad item and completes after the last comma. Before building: our own analysis of the consumer code it improves (CLAUDE.md, "the bar for a new mechanism"); a request alone is not the reason.
