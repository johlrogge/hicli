//! The one place hicli reads `bpaf`'s rendered prose, because `bpaf`'s error
//! type is private; every assumption about `bpaf`'s wording lives here and is
//! pinned in `tests/bpaf_contract.rs`.
//!
//! Two kinds of text are read (ADR-021 §5):
//!
//! - a usage error's message ([`BpafMessage`]): whether `bpaf` already
//!   suggested something, and whether an "expected …" sentence names an item;
//! - a parser's usage line ([`usage_fragment`], [`has_positional`]): what a
//!   value's items look like, and whether one of them is a positional —
//!   `bpaf`'s `Meta` is documented as not part of its public API.
//!
//! And one kind is written as `bpaf` would write it (ADR-023): what
//! `print_message` adds around a failure's text ([`printed`]), so a captured
//! run reads as a printed one.
//!
//! Neither the trail nor a usage line hicli prints reads text: both are
//! recorded from the parser tree (`src/command.rs`). Re-styling hicli's own
//! usage line (`help::styled`/`layout`, the bpaf#471 workaround) is not
//! interpretation, and stays in `src/help.rs`.

use bpaf::doc::{Doc, Style};
use bpaf::{ParseFailure, Parser};
use std::cell::RefCell;

/// A usage error's message as `bpaf` rendered it: `Doc::monochrome(true)` of
/// the `ParseFailure::Stderr` document.
pub(crate) struct BpafMessage(String);

impl BpafMessage {
    /// The rendered text of `doc`.
    pub(crate) fn of(doc: &Doc) -> Self {
        BpafMessage(doc.monochrome(true))
    }

    /// Whether the message already offers a suggestion: its text says "did
    /// you mean", in any case — `bpaf`'s own (`` no such command or
    /// positional: `gte`, did you mean `get`? ``) or one a hicli parser wrote
    /// into it (a curried group's, a `Choice`'s).
    pub(crate) fn has_suggestion(&self) -> bool {
        self.0.to_lowercase().contains("did you mean")
    }

    /// Whether this is an "expected …" sentence naming `item`: the first line
    /// starts with `expected ` and contains `` `item` ``, backticks included.
    ///
    /// `bpaf` names at most two expected items (`` expected `A` or `B` ``); a
    /// third is folded into "or more" and never named.
    pub(crate) fn expects(&self, item: &str) -> bool {
        let first = self.0.lines().next().unwrap_or("");
        first.starts_with("expected ") && first.contains(&format!("`{item}`"))
    }
}

/// The stream `print_message` writes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stream {
    Stdout,
    Stderr,
}

/// What `f.print_message(help::WIDTH)` writes, and where, without colour:
/// help and version followed by a newline (`println!`), a completion payload
/// as it is (`print!`), an error prefixed `Error: ` and followed by a newline
/// (`eprintln!`).
///
/// Byte for byte what is printed to a pipe, because `bpaf`'s monochrome
/// rendering wraps at `help::WIDTH` — pinned in `tests/bpaf_contract.rs`.
pub(crate) fn printed(f: &ParseFailure) -> (Stream, String) {
    match f {
        ParseFailure::Stdout(doc, full) => (Stream::Stdout, format!("{}\n", doc.monochrome(*full))),
        ParseFailure::Completion(payload) => (Stream::Stdout, payload.clone()),
        ParseFailure::Stderr(doc) => (Stream::Stderr, error(doc, crate::help::WIDTH)),
    }
}

/// What `ParseFailure::Stderr(doc).print_message(width)` writes to stderr,
/// without colour: `Error: `, `doc` rendered in full at `width`, a newline.
/// At `help::WIDTH` it is [`printed`]'s; a command's `Failure` renders at
/// `help::UNWRAPPED`, so its message is never wrapped (#22).
pub(crate) fn error(doc: &Doc, width: usize) -> String {
    format!("Error: {doc:width$}\n")
}

/// What `p`'s usage line shows for its own items — `SOURCE-NAME` — read
/// without running it, on one line however long (spike H-S2).
pub(crate) fn usage_fragment<T: 'static>(p: impl Parser<T> + 'static) -> String {
    let seen = RefCell::new(String::new());
    let _ = p.to_options().with_usage(|d| {
        *seen.borrow_mut() = format!("{d:10000}");
        d
    });
    seen.into_inner()
}

/// Whether a usage `fragment` — what `help::styled` reads — names a
/// positional item: a metavar that is not an option's value, i.e. one not
/// right after an `=` (ADR-020). `[--port=PORT] SOURCE` does,
/// `[--dry-run] [--depth=N]` does not.
///
/// Read from the rendered usage, not from `bpaf`'s `Meta`, which is
/// documented as not part of its public API.
pub(crate) fn has_positional(fragment: &str) -> bool {
    let spans = crate::help::styled(fragment);
    spans.iter().enumerate().any(|(i, (_, style))| {
        *style == Style::Metavar
            && !matches!(
                i.checked_sub(1).map(|p| &spans[p]),
                Some((text, Style::Text)) if text.ends_with('=')
            )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(text: &str) -> BpafMessage {
        BpafMessage::of(&Doc::from(text))
    }

    #[test]
    fn a_suggestion_is_detected_in_any_case() {
        assert!(msg("no such command: `stauts`, did you mean `status`?").has_suggestion());
        assert!(msg("No such command: `stauts`. Did you mean `status`?").has_suggestion());
        assert!(!msg("expected `HASH`, pass `--help` for usage information").has_suggestion());
    }

    #[test]
    fn expects_reads_an_expected_first_line_naming_the_item() {
        let m = msg("expected `HASH`, pass `--help` for usage information");
        assert!(m.expects("HASH"));
        assert!(!m.expects("HAS"));
        assert!(!m.expects("--recent=N"));
        let two = msg("expected `HASH` or `--recent=N`, pass `--help` for usage information");
        assert!(two.expects("HASH"));
        assert!(two.expects("--recent=N"));
    }

    #[test]
    fn expects_needs_the_backticks_and_the_expected_sentence() {
        assert!(!msg("expected HASH, pass `--help` for usage information").expects("HASH"));
        assert!(!msg("couldn't parse `HASH`: nope").expects("HASH"));
        // Only the first line counts.
        assert!(!msg("no such command\nexpected `HASH`").expects("HASH"));
    }

    #[test]
    fn a_third_alternative_is_never_named() {
        let m = msg("expected `A`, `B`, or more, pass `--help` for usage information");
        assert!(m.expects("A"));
        assert!(m.expects("B"));
        assert!(!m.expects("C"));
    }

    #[test]
    fn a_fragment_with_a_bare_metavar_has_a_positional() {
        for fragment in ["SOURCE-NAME", "[--port=PORT] SOURCE", "[QUERY]"] {
            assert!(has_positional(fragment), "{fragment}");
        }
    }

    #[test]
    fn a_fragment_of_options_only_has_no_positional() {
        for fragment in [
            "[--dry-run]",
            "[--dry-run] [--depth=N]",
            "--port=PORT",
            "-p=PORT",
            "(--a | --b=X)",
            "[-v]...",
        ] {
            assert!(!has_positional(fragment), "{fragment}");
        }
    }

    #[test]
    fn printed_frames_each_failure_as_print_message_does() {
        let help = ParseFailure::Stdout(Doc::from("help"), false);
        assert_eq!(printed(&help), (Stream::Stdout, "help\n".to_string()));
        let completion = ParseFailure::Completion("a\nb\n".into());
        assert_eq!(printed(&completion), (Stream::Stdout, "a\nb\n".to_string()));
        let error = ParseFailure::Stderr(Doc::from("boom"));
        assert_eq!(
            printed(&error),
            (Stream::Stderr, "Error: boom\n".to_string())
        );
    }

    /// `monochrome` renders at `bpaf`'s own width, `print_message` at
    /// hicli's: they must agree for a capture to be what is printed. This
    /// pins the agreement, against the real `help::WIDTH`; which width bpaf
    /// chose is a bpaf fact, pinned in `tests/bpaf_contract.rs`.
    #[test]
    fn monochrome_renders_at_hicli_width() {
        let doc = Doc::from(["word"; 40].join(" ").as_str());
        let width = crate::help::WIDTH;
        assert_eq!(doc.monochrome(true), format!("{doc:width$}"));
        assert_ne!(doc.monochrome(true), format!("{doc:10000}"), "it wraps");
    }

    #[test]
    fn usage_fragment_reads_a_parsers_items() {
        let p = bpaf::positional::<String>("SOURCE-NAME");
        assert_eq!(usage_fragment(p), "SOURCE-NAME");
    }
}
