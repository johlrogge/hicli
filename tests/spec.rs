//! The plan for the current milestone, 0.10, as a mikado-test specification
//! (`docs/PLANNING.md`): a tree of goals whose leaves are claims that run.
//!
//! `just spec` runs it and prints the report: what is done, what is open,
//! and the frontier, what to work on next. `just spec --emit goals` prints
//! the goals as a Markdown document. A goal is done when every claim it names
//! passes; a claim whose body is `todo!()` is a planned leaf and blocks it.
//!
//! Every claim is a `#[check]` with `#[case]` rows, the argv an `&[&str]`,
//! driven in-process through `App::run_captured`, `App::parse` and
//! `App::run_with_args`: no subprocess, no `set_var`, no file I/O at run time
//! (the release claim reads CHANGELOG.md with `include_str!`, at compile time). In
//! mikado-test 0.4 a test target sees only its own nodes, so a claim here
//! restates, in a few cases, what a libtest target such as
//! `tests/run_captured.rs` covers in full.

use mikado_test::{check, goal};

/// The harness: runs every node declared below and prints the report.
fn main() -> std::process::ExitCode {
    mikado_test::main()
}

/// 0.10, testing: a consumer tests a CLI built on hicli in-process — a command body
/// against a fake, a whole run's output as a value, an env option without set_var.
#[goal]
#[name("0.10, testing")]
struct Release0_10(
    ACommandBodyIsTestedAgainstAFake,
    ARunsOutputIsAValue,
    AnEnvOptionIsTestedWithoutSetVar,
    TheReleaseIsPublished,
);

/// A command's backend and writer are fields of the context: a test swaps
/// both and asserts what the command wrote and what hicli printed (#5).
#[goal(depends_on(fake_backend::a_command_runs_against_a_fake_backend))]
struct ACommandBodyIsTestedAgainstAFake;

/// `App::run_captured` returns what `App::run` prints, and its exit code
/// (#6, ADR-023).
#[goal(depends_on(
    captured::a_run_is_captured_as_run_prints_it,
    captured::a_captured_code_is_run_with_args_code,
))]
#[name("A run's output is a value")]
struct ARunsOutputIsAValue;

/// An `env = "VAR"` option is tested with the variable unset: the value is
/// typed as the flag, and the help shows the wiring (#7).
#[goal(depends_on(
    env_option::an_env_option_takes_its_value_from_the_flag,
    env_option::the_help_names_the_variable,
))]
#[name("An env option is tested without set_var")]
struct AnEnvOptionIsTestedWithoutSetVar;

/// 0.10.0 is cut, with its CHANGELOG, README and QUICKREF; the push and the
/// publish are the operator's (#9).
#[goal(depends_on(release::the_changelog_records_the_release))]
struct TheReleaseIsPublished;

/// #5: a command whose backend and writer live in the context, run against a
/// fake backend and a writer the test keeps, as QUICKREF's "A command end to
/// end against a fake backend" shows.
mod fake_backend {
    use super::check;
    use hicli::bpaf::pure;
    use hicli::{app, command, App, Failure};
    use std::{cell::RefCell, io::Write, rc::Rc};

    /// What the tracks come from: a server in `main`, a fake in a test.
    pub trait Tracks {
        /// The tracks, or why there are none.
        fn list(&self) -> Result<Vec<String>, String>;
    }

    /// The fake: a case value, up with its tracks or down with its error.
    pub enum Backend {
        /// The server answers with these tracks.
        Up(&'static [&'static str]),
        /// The server fails with this message.
        Down(&'static str),
    }

    impl Tracks for Backend {
        fn list(&self) -> Result<Vec<String>, String> {
            match self {
                Backend::Up(tracks) => Ok(tracks.iter().map(|t| t.to_string()).collect()),
                Backend::Down(error) => Err(error.to_string()),
            }
        }
    }

    /// The context: the backend and the writer the command prints to.
    pub struct Ctx {
        tracks: Box<dyn Tracks>,
        out: RefCell<Box<dyn Write>>,
    }

    /// List the tracks, one a line
    #[command]
    fn ls(ctx: &Ctx) -> Result<(), Failure> {
        let mut out = ctx.out.borrow_mut();
        for track in ctx.tracks.list()? {
            writeln!(out, "{track}")?;
        }
        Ok(())
    }

    /// The app under test.
    fn app() -> App<(), Ctx> {
        app! { globals: pure(()), commands: [ls] }
    }

    /// A writer the test keeps a handle on.
    #[derive(Clone, Default)]
    struct Shared(Rc<RefCell<Vec<u8>>>);

    impl Write for Shared {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.borrow_mut().write(b)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// `ls` writes the backend's tracks to the context's writer, and hicli
    /// prints the backend's failure and exits with its code.
    #[check]
    #[case::two_tracks(Backend::Up(&["a", "b"]), "a\nb\n", "", 0)]
    #[case::down(
        Backend::Down("server unreachable"),
        "",
        "Error: server unreachable\n",
        1
    )]
    pub fn a_command_runs_against_a_fake_backend(
        #[case] backend: Backend,
        #[case] out: &str,
        #[case] err: &str,
        #[case] code: u8,
    ) {
        let written = Shared::default();
        let ctx = Ctx {
            tracks: Box::new(backend),
            out: RefCell::new(Box::new(written.clone())),
        };
        let run = app().run_captured(["ls"], move |()| Ok(ctx));
        assert_eq!(String::from_utf8_lossy(&written.0.borrow()), out);
        assert_eq!(run.stdout(), "", "hicli prints nothing of its own");
        assert_eq!(run.stderr(), err);
        assert_eq!(run.code(), code);
    }
}

/// #6 (ADR-023): a whole run's output as a value, on `tests/run_captured.rs`'s
/// `playr` shape.
mod captured {
    use super::check;
    use hicli::bpaf::pure;
    use hicli::{app, command, App, Arg, Failure, Success};

    /// The shared context.
    pub struct Ctx;

    /// An audio output device
    #[derive(Debug, Clone, Arg)]
    #[arg(positional = "NAME")]
    pub struct Output(pub String);

    /// Whether the user confirmed
    #[derive(Debug, Clone, Arg)]
    #[arg(long = "yes")]
    pub struct Yes(pub bool);

    /// Select an audio output device
    #[command]
    fn set_output(output: Output, ctx: &Ctx) {
        let _ = (output.0, ctx);
    }

    /// Empty the archive
    #[command]
    fn empty(yes: Yes, ctx: &Ctx) -> Result<(), Failure> {
        let _ = ctx;
        if yes.0 {
            Ok(())
        } else {
            Err(Failure::usage(
                "this cannot be undone: pass --yes to confirm",
            ))
        }
    }

    /// Fail at run time
    #[command]
    fn sync(ctx: &Ctx) -> Result<(), Failure> {
        let _ = ctx;
        Err(Failure::runtime("server unreachable"))
    }

    /// Finish with a code of its own
    #[command]
    fn grep(ctx: &Ctx) -> Success {
        let _ = ctx;
        Success::code(7)
    }

    /// The app under test.
    fn app() -> App<(), Ctx> {
        app! { globals: pure(()), commands: [set_output, empty, sync, grep] }
            .bin_name("playr")
            .version("1.2.3")
    }

    /// The context, for every run.
    fn ok(_: ()) -> Result<Ctx, Failure> {
        Ok(Ctx)
    }

    /// What `run_captured` holds is what `run` prints: stdout, stderr and the
    /// code, exactly.
    #[check]
    #[case::version(&["--version"], "Version: 1.2.3\n\n", "", 0)]
    #[case::a_missing_positional(
        &["set-output"],
        "",
        "Error: expected `NAME`, pass `--help` for usage information\n\nUsage: playr set-output NAME\n",
        2
    )]
    #[case::a_typo(
        &["empyt"],
        "",
        "Error: no such command or positional: `empyt`, did you mean `empty`?\n\nUsage: playr COMMAND ...\n",
        2
    )]
    #[case::a_usage_failure(
        &["empty"],
        "",
        "Error: this cannot be undone: pass --yes to confirm\n\nUsage: playr empty [--yes]\n",
        2
    )]
    #[case::a_runtime_failure(&["sync"], "", "Error: server unreachable\n", 1)]
    #[case::a_success_with_its_code(&["grep"], "", "", 7)]
    pub fn a_run_is_captured_as_run_prints_it(
        #[case] args: &[&str],
        #[case] stdout: &str,
        #[case] stderr: &str,
        #[case] code: u8,
    ) {
        let run = app().run_captured(args.iter().copied(), ok);
        assert_eq!(run.stdout(), stdout);
        assert_eq!(run.stderr(), stderr);
        assert_eq!(run.code(), code);
    }

    /// A captured run's code is the code `run_with_args` returns for the same
    /// arguments.
    #[check]
    #[case::help(&["--help"])]
    #[case::a_missing_positional(&["set-output"])]
    #[case::a_runtime_failure(&["sync"])]
    #[case::a_success_with_its_code(&["grep"])]
    pub fn a_captured_code_is_run_with_args_code(#[case] args: &[&str]) {
        let captured = app().run_captured(args.iter().copied(), ok).code();
        assert_eq!(captured, app().run_with_args(args.iter().copied(), ok));
    }
}

/// #7: an `env = "VAR"` option, tested with the variable unset, as QUICKREF's
/// "An `env` option, without `set_var`" shows.
mod env_option {
    use super::check;
    use hicli::bpaf::pure;
    use hicli::{app, command, App, Arg};
    use std::cell::RefCell;

    /// The node to talk to
    #[derive(Debug, Clone, PartialEq, Arg)]
    #[arg(long = "node", metavar = "HOST", env = "HICLI_SPEC_NODE")]
    pub struct Node(pub String);

    /// The context: the node `ping` was given.
    #[derive(Default)]
    pub struct Ctx {
        seen: RefCell<Option<Node>>,
    }

    /// Check that the node answers
    #[command]
    fn ping(node: Node, ctx: &Ctx) {
        *ctx.seen.borrow_mut() = Some(node);
    }

    /// The app under test.
    fn app() -> App<(), Ctx> {
        app! { globals: pure(()), commands: [ping] }
    }

    /// The value typed as the flag reaches the command.
    #[check]
    #[case::flag(&["ping", "--node", "x"], "x")]
    pub fn an_env_option_takes_its_value_from_the_flag(#[case] args: &[&str], #[case] value: &str) {
        let (_, invocation) = app().parse(args.iter().copied()).expect("a parse");
        let ctx = Ctx::default();
        invocation.run(&ctx).expect("ping succeeds");
        assert_eq!(ctx.seen.take(), Some(Node(value.into())));
    }

    /// The help names the variable the option reads.
    #[check]
    #[case::help(&["ping", "--help"], "[env:HICLI_SPEC_NODE: N/A]")]
    pub fn the_help_names_the_variable(#[case] args: &[&str], #[case] shown: &str) {
        let help = app().run_captured(args.iter().copied(), |_| Ok(Ctx::default()));
        assert!(help.stdout().contains(shown), "{}", help.stdout());
    }
}

/// #9: the release itself, a planned leaf until it is cut.
mod release {
    use super::check;

    /// The CHANGELOG has a section for the release.
    const CHANGELOG: &str = include_str!("../CHANGELOG.md");

    /// CHANGELOG.md has a section for the release.
    #[check]
    #[case::v0_10("0.10.0")]
    pub fn the_changelog_records_the_release(#[case] version: &str) {
        let heading = format!("## [{version}]");
        assert!(
            CHANGELOG.contains(&heading),
            "CHANGELOG.md has no {heading}"
        );
    }
}
