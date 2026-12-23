//! How a run ends: a value before it is printed (ADR-023).
//!
//! Everything [`App::run`](crate::App::run) does up to the end of a run is
//! pure and ends in an [`Ending`]. [`Ending::print`] is the one place hicli's
//! own output reaches a stream; [`Ending::capture`] renders the same ending as
//! a [`Captured`] instead.

use crate::bpaf_text::{self, Stream};
use crate::help;
use crate::outcome::Failure;
use crate::stop::Stop;
use bpaf::doc::Doc;
use bpaf::ParseFailure;

/// What a run ends in: nothing to print, output for stdout, or an error for
/// stderr — and the exit code.
#[derive(Debug)]
pub(crate) enum Ending {
    /// A [`Success`](crate::Success): its code, and not a word.
    Quiet(u8),
    /// `bpaf`'s help, version or completion output, as it came, and its exit
    /// code ([`Stop::exit_code`]).
    Stdout(ParseFailure, u8),
    /// A usage error from the parse, printed `Error: …` at `help::WIDTH`, as
    /// `bpaf` lays its own text out, and its exit code.
    Stderr(Doc, u8),
    /// A command's or a context's [`Failure`], printed `Error: …` at
    /// `help::UNWRAPPED`: its message is the author's text and is never
    /// wrapped (#22). A `Failure::Usage`'s usage line comes laid out already.
    Failure(Doc, u8),
}

impl Ending {
    /// A [`Failure`] printed as written (`help::verbatim`), with its code.
    pub(crate) fn failure(f: &Failure) -> Self {
        Ending::Failure(help::verbatim(f.message()), f.code())
    }

    /// A parse's [`Stop`]: a usage error's whole explanation, or `bpaf`'s
    /// output untouched.
    pub(crate) fn stop(stop: Stop) -> Self {
        let code = stop.exit_code();
        match stop {
            Stop::Usage(e) => Ending::Stderr(e.doc(), code),
            Stop::Output(f) => Ending::Stdout(f, code),
        }
    }

    /// The exit code the run ends with.
    fn code(&self) -> u8 {
        match self {
            Ending::Quiet(code)
            | Ending::Stdout(_, code)
            | Ending::Stderr(_, code)
            | Ending::Failure(_, code) => *code,
        }
    }

    /// What there is to print, as `bpaf`'s failure — `print_message` is the
    /// printer — and the width it is rendered at.
    fn into_bpaf(self) -> Option<(ParseFailure, usize)> {
        match self {
            Ending::Quiet(_) => None,
            Ending::Stdout(f, _) => Some((f, help::WIDTH)),
            Ending::Stderr(doc, _) => Some((ParseFailure::Stderr(doc), help::WIDTH)),
            Ending::Failure(doc, _) => Some((ParseFailure::Stderr(doc), help::UNWRAPPED)),
        }
    }

    /// Print through `bpaf`'s `print_message` — its one coloured path
    /// (ADR-015) — and return the exit code.
    pub(crate) fn print(self) -> u8 {
        let code = self.code();
        if let Some((f, width)) = self.into_bpaf() {
            f.print_message(width);
        }
        code
    }

    /// What [`Ending::print`] would print, monochrome, as a value.
    pub(crate) fn capture(self) -> Captured {
        let code = self.code();
        let printed = match self.into_bpaf() {
            None => Printed::Nothing,
            Some((ParseFailure::Stderr(doc), width)) => {
                Printed::Stderr(bpaf_text::error(&doc, width))
            }
            Some((f, _)) => match bpaf_text::printed(&f) {
                (Stream::Stdout, text) => Printed::Stdout(text),
                (Stream::Stderr, text) => Printed::Stderr(text),
            },
        };
        Captured { code, printed }
    }
}

/// What a run printed, and the code it exited with: what
/// [`App::run_captured`](crate::App::run_captured) returns.
///
/// Exactly what [`App::run`](crate::App::run) writes to a pipe — the same
/// bytes, never coloured: help or `--version` on stdout; a usage error, a
/// command's [`Failure`] or a context's failure on stderr, `Error: ` prefix
/// included. A run prints to one stream at most, so the other is `""`.
///
/// Only what hicli itself prints is here. A command's own output is not: the
/// context owns the command's writer (ADR-023).
#[must_use]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Captured {
    code: u8,
    printed: Printed,
}

/// The one stream a run wrote to, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Printed {
    Nothing,
    Stdout(String),
    Stderr(String),
}

impl Captured {
    /// The process exit code, as [`App::run_with_args`](crate::App::run_with_args)
    /// returns it.
    pub fn code(&self) -> u8 {
        self.code
    }

    /// What the run printed to stdout: help, version or a completion
    /// payload. `""` when it printed nothing there.
    pub fn stdout(&self) -> &str {
        match &self.printed {
            Printed::Stdout(text) => text,
            Printed::Nothing | Printed::Stderr(_) => "",
        }
    }

    /// What the run printed to stderr: `Error: …` and a newline. `""` when it
    /// printed nothing there.
    pub fn stderr(&self) -> &str {
        match &self.printed {
            Printed::Stderr(text) => text,
            Printed::Nothing | Printed::Stdout(_) => "",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Success;

    #[test]
    fn a_quiet_ending_prints_nothing() {
        let c = Ending::Quiet(7).capture();
        assert_eq!((c.code(), c.stdout(), c.stderr()), (7, "", ""));
        assert_eq!(Ending::Quiet(Success::OK.get()).print(), 0);
    }

    #[test]
    fn a_failure_ends_on_stderr_with_its_code() {
        let c = Ending::failure(&Failure::runtime("boom")).capture();
        assert_eq!((c.code(), c.stdout(), c.stderr()), (1, "", "Error: boom\n"));
        let c = Ending::failure(&Failure::usage("u")).capture();
        assert_eq!((c.code(), c.stderr()), (2, "Error: u\n"));
    }

    /// Under 100 columns a `Failure` prints byte for byte as it did when it
    /// rendered at `help::WIDTH`: the width is read only where a line would
    /// wrap. Over 100 it is kept whole (#22).
    #[test]
    fn a_failure_renders_as_at_width_until_it_would_wrap() {
        let msg = "could not load:\n  /music: no such directory\n\n    try `playr init`";
        let before = bpaf_text::printed(&ParseFailure::Stderr(help::verbatim(msg))).1;
        let c = Ending::failure(&Failure::runtime(msg)).capture();
        assert_eq!(c.stderr(), before);
        assert_eq!(c.stderr(), format!("Error: {msg}\n"));

        let long = format!("cannot open /{}: denied", ["dir"; 40].join("/"));
        let c = Ending::failure(&Failure::runtime(&long)).capture();
        assert_eq!(c.stderr(), format!("Error: {long}\n"));
    }

    #[test]
    fn output_ends_on_stdout_with_zero() {
        let help = ParseFailure::Stdout(Doc::from("help"), false);
        let c = Ending::stop(Stop::Output(help)).capture();
        assert_eq!((c.code(), c.stdout(), c.stderr()), (0, "help\n", ""));
        let completion = ParseFailure::Completion("x\n".into());
        let c = Ending::stop(Stop::Output(completion)).capture();
        assert_eq!((c.code(), c.stdout()), (0, "x\n"));
    }

    #[test]
    fn print_returns_the_code_it_captures() {
        assert_eq!(Ending::failure(&Failure::runtime("boom")).print(), 1);
        assert_eq!(Ending::failure(&Failure::usage("u")).print(), 2);
    }
}
