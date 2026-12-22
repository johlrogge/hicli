//! `App::run_captured` (ADR-023, #14): a run's output as a value — what
//! `App::run` prints to a pipe, byte for byte, and the exit code.
//!
//! Each expectation is built from a seam that does not print (`App::parse`'s
//! `Stop`) plus `print_message`'s framing (`Error: `, the trailing newline),
//! or spelled out where the text is stable. A capture is rendered monochrome,
//! so what it holds does not depend on the `color` feature.

use hicli::bpaf::pure;
use hicli::{app, cli, command, App, Arg, Failure, Stop, Success};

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
    let _ = (output, ctx);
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

/// Fail with a message longer than a line
#[command]
fn long(ctx: &Ctx) -> Result<(), Failure> {
    let _ = ctx;
    Err(Failure::usage(LONG))
}

/// 105 columns: `bpaf` wraps it at 100, not counting the `Error: ` prefix.
const LONG: &str = "this message is long enough that it cannot fit on one line of a hundred \
                    columns and so it wraps once here";

fn app() -> App<(), Ctx> {
    app! { globals: pure(()), commands: [set_output, empty, sync, grep, long] }
        .bin_name("playr")
        .version("1.2.3")
}

fn ok(_: ()) -> Result<Ctx, Failure> {
    Ok(Ctx)
}

#[test]
fn help_is_captured_on_stdout() {
    let out = app().run_captured(cli! { --help }, ok);
    let help = app().parse(cli! { --help }).err().expect("--help stops");
    assert_eq!(out.stdout(), format!("{}\n", help.unwrap_stdout()));
    assert!(out.stdout().starts_with("Usage: playr COMMAND ...\n"));
    assert_eq!(out.stderr(), "");
    assert_eq!(out.code(), 0);
}

#[test]
fn version_is_captured_on_stdout() {
    let out = app().run_captured(cli! { --version }, ok);
    assert_eq!(out.stdout(), "Version: 1.2.3\n\n");
    assert_eq!(out.stderr(), "");
    assert_eq!(out.code(), 0);
}

#[test]
fn a_usage_error_is_captured_as_run_prints_it() {
    let out = app().run_captured(cli! { set-output }, ok);
    let Err(Stop::Usage(e)) = app().parse(cli! { set-output }) else {
        panic!("a usage error")
    };
    assert_eq!(out.stderr(), format!("Error: {e}\n"));
    assert_eq!(
        out.stderr(),
        "Error: expected `NAME`, pass `--help` for usage information\n\
         \n\
         Usage: playr set-output NAME\n"
    );
    assert_eq!(out.stdout(), "");
    assert_eq!(out.code(), 2);
}

#[test]
fn a_typo_is_captured_with_its_suggestion() {
    let out = app().run_captured(cli! { empyt }, ok);
    assert_eq!(
        out.stderr(),
        "Error: no such command or positional: `empyt`, did you mean `empty`?\n\
         \n\
         Usage: playr COMMAND ...\n"
    );
    assert_eq!(out.code(), 2);
}

#[test]
fn a_commands_usage_failure_is_captured_with_its_usage_line() {
    let out = app().run_captured(cli! { empty }, ok);
    assert_eq!(
        out.stderr(),
        "Error: this cannot be undone: pass --yes to confirm\n\
         \n\
         Usage: playr empty [--yes]\n"
    );
    assert_eq!(out.stdout(), "");
    assert_eq!(out.code(), 2);
}

#[test]
fn a_runtime_failure_is_captured_without_a_usage_line() {
    let out = app().run_captured(cli! { sync }, ok);
    assert_eq!(out.stderr(), "Error: server unreachable\n");
    assert_eq!(out.stdout(), "");
    assert_eq!(out.code(), 1);
}

#[test]
fn a_context_failure_is_captured() {
    let out = app().run_captured(cli! { set-output hdmi }, |()| {
        Err(Failure::runtime("no config at ~/.playr"))
    });
    assert_eq!(out.stderr(), "Error: no config at ~/.playr\n");
    assert_eq!(out.code(), 1);
}

#[test]
fn a_success_prints_nothing_and_keeps_its_code() {
    let out = app().run_captured(cli! { grep }, ok);
    assert_eq!((out.code(), out.stdout(), out.stderr()), (7, "", ""));
    let out = app().run_captured(cli! { empty --yes }, ok);
    assert_eq!((out.code(), out.stdout(), out.stderr()), (0, "", ""));
}

#[test]
fn a_long_message_wraps_at_a_hundred_columns() {
    assert!(LONG.len() > 100);
    let out = app().run_captured(cli! { long }, ok);
    assert_eq!(
        out.stderr(),
        "Error: this message is long enough that it cannot fit on one line of a hundred columns \
         and so it wraps once\nhere\n\nUsage: playr long\n"
    );
    assert_eq!(out.code(), 2);
}

#[test]
fn the_code_is_run_with_args_code() {
    for args in [
        cli! { --help },
        cli! { set-output },
        cli! { empty },
        cli! { sync },
        cli! { grep },
    ] {
        let captured = app().run_captured(args.clone(), ok).code();
        assert_eq!(captured, app().run_with_args(&args, ok), "{args:?}");
    }
}
