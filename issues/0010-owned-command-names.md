---
status: open
---

# Owned command names for runtime-built trees, plus `Command::unavailable`

GitHub #10 (important). Names are `&'static str`, so trees built at runtime (mdma's per-node packages) need `Box::leak`. Done: owned names (`Cow<'static, str>` or similar) through `Command`, `Mount`, `Invocation` and `ExternalCommand`, and a way to show a command as unavailable. Before building: our own analysis of the consumer code it improves (CLAUDE.md, "the bar for a new mechanism"); a request alone is not the reason.
