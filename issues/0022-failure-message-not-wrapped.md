---
status: done
---

# A command's `Failure` message is printed unwrapped

From ctx (Ludwig question 634), moving from clap: "Failure messages are wrapped at 100 columns even when stderr is not a terminal (app.rs ~376), so an error containing a long path is split at a space and grep/tests on it break."

Confirmed: `help::verbatim` keeps the author's lines, but `print_message` (and `Captured`, monochrome) renders the `Doc` at `help::WIDTH`, so a line over 100 columns wraps at a space; `a_failure_message_loses_a_trailing_newline_and_wraps_long_lines` pins that today. The message is the author's text, written for scripts and logs as much as for eyes.

Done: a `Failure`'s own message prints exactly as written, every line whole, terminal or not, in `run` and `run_captured`; hicli's own parts (usage line, hints) keep their layout. The test above flips to assert no wrap; a run_captured test with a 150-column path. Decide whether a `Failure::Usage`'s message follows the same rule (it should: also the author's text). Semver: output change only, note it in the CHANGELOG.

Fixed in 0.10.1 (hotfix): a Failure's message renders at an unwrapped width (`help::UNWRAPPED`), through the same Doc and print_message, so colour stays; Failure::Usage too. bpaf's own usage errors unchanged.
