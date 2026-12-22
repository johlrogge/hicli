---
status: open
---

# Choice with parameterised values (`key:camelot`)

GitHub #37. `Choice` fits only fieldless enums, so `ViewField::Key(KeyFormat)` loses derived completion and did-you-mean. Done: a variant holding a `Choice` completes and suggests at both levels. Before building: our own analysis of the consumer code it improves (CLAUDE.md, "the bar for a new mechanism"); a request alone is not the reason.
