---
status: open
---

# An unknown `help` gets a weak suggestion

From ctx (Ludwig message 645): "unknown command 'help' gets 'did you mean shell?' — a weak suggestion; maybe a distance threshold, or special-case help → --help."

Found (ctx's commands, message 648: update, last, root, repos, to, shell, branches; no globals): the suggestion is bpaf's. bpaf 0.9.27 `meta_youmean::suggest` offers any command within Damerau-Levenshtein distance 1 to 3, whatever the word's length, and `help` is 2 from `shell`. hicli's own `closest` (one edit under six letters) would not suggest it, but hicli keeps bpaf's failure as it came and adds its own only where bpaf said nothing (ADR-021). Reproduce with a test: an app with a `shell` command, `help` → bpaf's `did you mean \`shell\``.

Then decide, against the bar in CLAUDE.md: clap users and scripts type `cmd help`. Options: hicli's threshold over bpaf's (dropping a suggestion bpaf made means rewriting bpaf's message, against ADR-021, so it needs a new fact there); answer a bare `help` (in a command's place, no command of that name) like `--help`; or say "Pass `--help`" with no suggestion. A `help` subcommand is a new mechanism, so it needs our own analysis of ctx's and mdma-cli's use, not this request alone.
