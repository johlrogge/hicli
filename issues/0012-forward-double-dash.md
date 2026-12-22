---
status: open
---

# Forward `--` to external commands

GitHub #16 (nice-to-have). bpaf consumes `--`, so git-style externals never see raw trailing arguments, which plugins may need. Done: `--` and what follows reach the external unchanged. Before building: our own analysis of the consumer code it improves (CLAUDE.md, "the bar for a new mechanism"); a request alone is not the reason.
