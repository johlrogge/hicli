---
status: open
---

# Completers see the parsed globals (a context)

GitHub #13 (important) and #47. Completers are `fn(&str)`, so `mdma --node x playlist get <TAB>` completes against the wrong node, and completion can't be tested in-process without `set_var`. Done: a completer can receive the leniently parsed globals or an app-supplied context. Deferred in CLAUDE.md as "globals-aware completion"; before building: our own analysis of the consumer code it improves (CLAUDE.md, "the bar for a new mechanism"); a request alone is not the reason.
