---
status: open
---

# An unknown `help` gets a weak suggestion

From ctx (Ludwig message 645): "unknown command 'help' gets 'did you mean shell?' — a weak suggestion; maybe a distance threshold, or special-case help → --help."

hicli's own `closest` allows one edit for a four-letter word, and `help` is two edits from `shell`, so the suggestion may come from bpaf's own did-you-mean (hicli adds one only where bpaf said nothing); `just demo help` suggests nothing. First find which side says it, with ctx's tree (ask ctx for the command names) and a test.

Then decide, against the bar in CLAUDE.md: clap users and scripts type `cmd help`. Options: answer a bare `help` (in a command's place, no command of that name) like `--help`; or say "Pass `--help`" with no suggestion. A `help` subcommand is a new mechanism, so it needs our own analysis of ctx's and mdma-cli's use, not this request alone.
