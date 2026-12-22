---
status: open
---

# Require at least one value for a variadic positional

GitHub #49. `mdma cdj stick <PLAYLIST>...` wraps its argument in a type that fails when empty. Done: a declared one-or-more, rendered in usage and enforced as a usage error. Note `Vec<T>` of an argument type is itself deferred in CLAUDE.md. Before building: our own analysis of the consumer code it improves (CLAUDE.md, "the bar for a new mechanism"); a request alone is not the reason.
