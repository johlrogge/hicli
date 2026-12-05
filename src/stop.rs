//! Why a parse produced no [`Invocation`](crate::Invocation): [`Stop`] and
//! [`UsageError`] (ADR-021).

use crate::help;
use bpaf::doc::Doc;
use bpaf::ParseFailure;
use std::fmt;

/// Why a parse produced no [`Invocation`](crate::Invocation): a usage error,
/// or output to print.
///
/// What [`App::parse`](crate::App::parse) returns instead of `bpaf`'s
/// `ParseFailure`. Help, version and completion are `bpaf`'s own output,
/// untouched, in [`Stop::Output`]; a usage error is a [`UsageError`], which
/// keeps `bpaf`'s failure as it came and adds what hicli knows about it.
///
/// ```
/// # use hicli::bpaf::pure;
/// # use hicli::{cli, App, Stop};
/// let app = || {
///     App::new(pure(()))
///         .version("1.2.3")
///         .command(hicli::command("ls", "list tracks", pure(()), |(), _: &()| {}))
/// };
/// let version = app().parse(cli! { --version }).err().expect("--version short-circuits");
/// assert!(matches!(version, Stop::Output(_)));
/// assert_eq!(version.exit_code(), 0);
/// assert_eq!(version.unwrap_stdout(), "Version: 1.2.3\n");
///
/// let Err(Stop::Usage(e)) = app().parse(cli! { l }) else { panic!("a usage error") };
/// assert_eq!(e.suggestion(), Some("ls"));
/// assert_eq!(Stop::Usage(e).exit_code(), 2);
/// ```
#[derive(Clone, Debug)]
pub enum Stop {
    /// The arguments were wrong: exit `2`, printed to stderr as `Error: …`.
    Usage(UsageError),
    /// `--help`, `--version` or a completion request: `bpaf`'s output, exit
    /// `0`. Never `bpaf`'s `Stderr` variant.
    Output(ParseFailure),
}

impl Stop {
    /// The process exit code: `2` for a usage error, `0` for output.
    pub fn exit_code(&self) -> u8 {
        match self {
            Stop::Usage(_) => 2,
            Stop::Output(_) => 0,
        }
    }

    /// The usage error as [`App::run`](crate::App::run) prints it, minus
    /// `Error: ` and colour — the [`UsageError`]'s `Display`. For tests;
    /// mirrors `bpaf`'s `ParseFailure::unwrap_stderr`.
    ///
    /// # Panics
    ///
    /// Panics if this is output, not a usage error.
    #[track_caller]
    pub fn unwrap_stderr(self) -> String {
        match self {
            Stop::Usage(e) => e.to_string(),
            Stop::Output(f) => panic!("not a usage error: {f:?}"),
        }
    }

    /// The output `bpaf` would print to stdout: help, version or a
    /// completion payload. For tests; mirrors `bpaf`'s
    /// `ParseFailure::unwrap_stdout`.
    ///
    /// # Panics
    ///
    /// Panics if this is a usage error.
    #[track_caller]
    pub fn unwrap_stdout(self) -> String {
        match self {
            Stop::Output(f) => f.unwrap_stdout(),
            Stop::Usage(e) => panic!("not output: {e:?}"),
        }
    }

    /// `bpaf`'s own failure, untouched: a usage error's original, or the
    /// output itself. Nothing hicli added comes with it.
    pub fn into_bpaf(self) -> ParseFailure {
        match self {
            Stop::Usage(e) => e.into_bpaf(),
            Stop::Output(f) => f,
        }
    }

    /// Print to the right stream, through `bpaf`'s `print_message` — its one
    /// coloured path (ADR-015). A usage error prints its whole explanation,
    /// prefixed `Error: `; output prints as `bpaf` would.
    pub(crate) fn print(&self) {
        match self {
            Stop::Usage(e) => ParseFailure::Stderr(e.doc()).print_message(help::WIDTH),
            Stop::Output(f) => f.print_message(help::WIDTH),
        }
    }
}

/// A usage error from a parse: `bpaf`'s sentence, and what hicli knows about
/// it.
///
/// Its `Display` is exactly what [`App::run`](crate::App::run) prints, minus
/// the `Error: ` prefix and colour: `bpaf`'s message, one line per hint, a
/// `did you mean` line when there is a suggestion, a blank line, and the usage
/// line of the command the parse reached.
///
/// ```text
/// expected `COMMAND ...`, got `r`. Pass `--help` for usage information
/// did you mean `rm`?
///
/// Usage: mdma queue COMMAND ...
/// ```
///
/// Each part is also a value of its own, so a test asserts one fact at a time
/// and a consumer can render them its own way. `bpaf`'s failure is never
/// hidden: [`UsageError::into_bpaf`] and [`UsageError::as_bpaf`] return it as
/// it came.
///
/// It does **not** implement [`std::error::Error`], deliberately: with it, `?`
/// inside a command would turn it into a runtime [`Failure`](crate::Failure)
/// (exit `1`) through ADR-012's blanket conversion, and a usage error is exit
/// `2`.
///
/// # Known limitation
///
/// An error about a word *before* the command word — a mistyped global, say
/// — shows that command's usage line: `bpaf` runs the subcommand before it
/// rejects leftover words, and its message carries no position.
#[derive(Clone, Debug)]
pub struct UsageError(Box<Parts>);

/// A [`UsageError`]'s parts, boxed so a `Result<_, Stop>` stays small.
#[derive(Clone, Debug)]
struct Parts {
    /// `bpaf`'s failure as it came: always `ParseFailure::Stderr`.
    original: ParseFailure,
    /// What to do about a missing argument, one per line.
    hints: Vec<&'static str>,
    /// hicli's `did you mean`, when `bpaf` offered none (ADR-002).
    suggestion: Option<&'static str>,
    /// The path of the deepest command the parse reached; empty at the top
    /// level.
    command: Vec<&'static str>,
    /// That command's usage line, styled.
    usage: Doc,
}

impl UsageError {
    /// A usage error from `bpaf`'s `original` failure — a
    /// `ParseFailure::Stderr` — and what hicli knows about it.
    pub(crate) fn new(
        original: ParseFailure,
        hints: Vec<&'static str>,
        suggestion: Option<&'static str>,
        command: Vec<&'static str>,
        usage: Doc,
    ) -> Self {
        debug_assert!(matches!(original, ParseFailure::Stderr(_)));
        UsageError(Box::new(Parts {
            original,
            hints,
            suggestion,
            command,
            usage,
        }))
    }

    /// `bpaf`'s message, plain: the sentence it would have printed on its own.
    pub fn message(&self) -> String {
        self.0.original.clone().unwrap_stderr()
    }

    /// What to do about a missing argument, one line each, in the order the
    /// parse met them.
    pub fn hints(&self) -> &[&'static str] {
        &self.0.hints
    }

    /// hicli's `did you mean`: a listed command near the word typed where a
    /// command goes, when `bpaf` suggested nothing itself. `None` when `bpaf`
    /// did — its suggestion is part of [`message`](UsageError::message).
    pub fn suggestion(&self) -> Option<&'static str> {
        self.0.suggestion
    }

    /// The path of the deepest command the parse reached — the command whose
    /// usage line is shown — as [`Invocation::path`](crate::Invocation::path)
    /// spells it: canonical names, never an alias. Empty when the parse
    /// reached no command.
    pub fn command(&self) -> &[&'static str] {
        &self.0.command
    }

    /// That command's usage line, plain: `"Usage: mdma queue rm HASH"`.
    pub fn usage(&self) -> String {
        self.0.usage.monochrome(true)
    }

    /// `bpaf`'s failure as it came, without anything hicli added.
    pub fn into_bpaf(self) -> ParseFailure {
        self.0.original
    }

    /// `bpaf`'s failure as it came, borrowed.
    pub fn as_bpaf(&self) -> &ParseFailure {
        &self.0.original
    }

    /// The whole explanation, styled: what [`Stop::print`] prints.
    pub(crate) fn doc(&self) -> Doc {
        let p = &self.0;
        let ParseFailure::Stderr(msg) = &p.original else {
            unreachable!("a usage error's original is bpaf's Stderr")
        };
        help::explained(msg, &p.hints, p.suggestion, &p.usage)
    }
}

impl fmt::Display for UsageError {
    /// Exactly what [`App::run`](crate::App::run) prints, minus `Error: ` and
    /// colour.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.doc().monochrome(true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage_error() -> UsageError {
        UsageError::new(
            ParseFailure::Stderr(Doc::from("boom")),
            Vec::new(),
            Some("status"),
            vec!["queue"],
            Doc::from("Usage: x queue COMMAND ..."),
        )
    }

    #[test]
    fn exit_codes() {
        assert_eq!(Stop::Usage(usage_error()).exit_code(), 2);
        let help = Stop::Output(ParseFailure::Stdout(Doc::from("help"), false));
        assert_eq!(help.exit_code(), 0);
        assert_eq!(
            Stop::Output(ParseFailure::Completion("x\n".into())).exit_code(),
            0
        );
    }

    #[test]
    fn the_accessors_keep_each_part() {
        let e = usage_error();
        assert_eq!(e.message(), "boom");
        assert!(e.hints().is_empty());
        assert_eq!(e.suggestion(), Some("status"));
        assert_eq!(e.command(), ["queue"]);
        assert_eq!(e.usage(), "Usage: x queue COMMAND ...");
        assert_eq!(e.as_bpaf().clone().unwrap_stderr(), "boom");
        assert_eq!(
            e.to_string(),
            "boom\ndid you mean `status`?\n\nUsage: x queue COMMAND ..."
        );
        assert_eq!(e.into_bpaf().unwrap_stderr(), "boom");
    }

    #[test]
    fn unwrap_stderr_is_the_display() {
        let e = usage_error();
        assert_eq!(Stop::Usage(e.clone()).unwrap_stderr(), e.to_string());
    }

    #[test]
    #[should_panic(expected = "not a usage error")]
    fn unwrap_stderr_panics_on_output() {
        let _ = Stop::Output(ParseFailure::Stdout(Doc::from("help"), false)).unwrap_stderr();
    }

    #[test]
    #[should_panic(expected = "not output")]
    fn unwrap_stdout_panics_on_a_usage_error() {
        let _ = Stop::Usage(usage_error()).unwrap_stdout();
    }

    #[test]
    fn unwrap_stdout_is_bpafs() {
        let help = Stop::Output(ParseFailure::Stdout(Doc::from("help"), false));
        assert_eq!(help.unwrap_stdout(), "help");
    }

    #[test]
    fn into_bpaf_is_the_original() {
        let out = Stop::Usage(usage_error()).into_bpaf();
        assert_eq!(out.unwrap_stderr(), "boom");
        let help = Stop::Output(ParseFailure::Completion("x\n".into())).into_bpaf();
        assert_eq!(help.unwrap_stdout(), "x\n");
    }
}
