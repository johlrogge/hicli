---
status: open
---

# First adopter: migrate moniker's CLI onto hicli

The current milestone (ROADMAP). Replace moniker's `Cli`/enums/`dispatch()` match with `#[command]`/`#[group]`/`app!`, keep `bases/cli` parser-free, and prove exit-code and `.feature` journey parity. `docs/sketches/moniker.rs` is the target shape. The code change lands in moniker; what it teaches about hicli's model is filed here as issues of their own.
