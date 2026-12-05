//! `env = "VAR"` with the variable exported but empty (#40, ADR-019
//! amendment): it counts as unset, as in clap. Under `Option<T>` the value is
//! `None`, a required option reports what an unset variable reports, and
//! `--help` shows no `[env:…]` line for it while it is empty. A typed empty
//! value is still an error, and is never blamed on the variable.
//!
//! The variables are set by the one test in this binary, so nothing else in
//! the process reads the environment while they change.

use std::cell::RefCell;
use std::str::FromStr;

use hicli::bpaf::pure;
use hicli::{app, cli, command, App, Arg, Choice, Stop};

const ORIGIN: &str = "HICLI_ENV_EMPTY_ORIGIN";
const NODE: &str = "HICLI_ENV_EMPTY_NODE";
const FACTS: &str = "HICLI_ENV_EMPTY_FACTS";

/// Where the facts came from
#[derive(Debug, Clone, PartialEq, Eq, Arg)]
#[arg(long = "origin", metavar = "KIND", env = "HICLI_ENV_EMPTY_ORIGIN")]
pub struct Origin(pub String);

impl FromStr for Origin {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            Err("must not be empty")
        } else {
            Ok(Origin(s.to_string()))
        }
    }
}

/// The node to talk to
#[derive(Debug, Clone, PartialEq, Eq, Arg)]
#[arg(
    long = "node",
    short = 'n',
    metavar = "HOST",
    env = "HICLI_ENV_EMPTY_NODE"
)]
pub struct Node(pub Option<String>);

/// Which facts to read
#[derive(Debug, Clone, Copy, PartialEq, Eq, Choice, Arg)]
#[arg(long = "facts", metavar = "SOURCE", env = "HICLI_ENV_EMPTY_FACTS")]
pub enum Facts {
    /// The replica's
    Replica,
    /// The node's
    Node,
}

/// What a command was handed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seen {
    /// `need`'s origin.
    Need(Origin),
    /// `maybe`'s node and facts.
    Maybe(Node, Option<Facts>),
}

/// Records what the command was handed.
#[derive(Default)]
pub struct Ctx {
    seen: RefCell<Option<Seen>>,
}

/// Needs an origin
#[command]
pub fn need(origin: Origin, ctx: &Ctx) {
    *ctx.seen.borrow_mut() = Some(Seen::Need(origin));
}

/// Maybe a node, maybe facts
#[command]
pub fn maybe(node: Node, facts: Option<Facts>, ctx: &Ctx) {
    *ctx.seen.borrow_mut() = Some(Seen::Maybe(node, facts));
}

// Built again after every change to the environment: `env` is decided when
// the parser is built.
fn app() -> App<(), Ctx> {
    app! { globals: pure(()), commands: [need, maybe] }
}

/// What the command was handed.
fn handed(args: Vec<String>) -> Seen {
    let (_, inv) = app().parse(args).expect("parses");
    let ctx = Ctx::default();
    inv.run(&ctx).expect("runs");
    ctx.seen.take().expect("the command ran")
}

/// `app <args…>`'s usage error, which must exit 2.
fn error_of(args: Vec<String>) -> String {
    let e = app().parse(args).err().expect("a usage error");
    assert_eq!(e.exit_code(), 2);
    match e {
        Stop::Usage(e) => e.message(),
        Stop::Output(o) => panic!("not a usage error: {o:?}"),
    }
}

#[test]
fn an_exported_empty_variable_counts_as_unset() {
    // Edition 2021: `set_var` is a safe function, and this crate forbids
    // `unsafe`. Sound here because this is the only test in its binary, so no
    // other thread reads or writes the environment meanwhile.
    for var in [ORIGIN, NODE, FACTS] {
        std::env::set_var(var, "");
    }
    assert_eq!(
        handed(cli! { maybe }),
        Seen::Maybe(Node(None), None),
        "empty is unset under Option"
    );

    // A required option reports exactly what an unset variable reports.
    let empty = error_of(cli! { need });
    assert_eq!(
        empty,
        "expected `--origin=KIND`, pass `--help` for usage information"
    );
    std::env::remove_var(ORIGIN);
    assert_eq!(error_of(cli! { need }), empty);
    std::env::set_var(ORIGIN, "");

    // A typed empty value is still an error, and not the variable's.
    assert_eq!(
        error_of(vec!["need".into(), "--origin=".into()]),
        "couldn't parse `--origin=\"\"`: must not be empty"
    );

    // While empty, `--help` has no `[env:…]` line for the option.
    let help = app()
        .parse(cli! { need --help })
        .err()
        .expect("help")
        .unwrap_stdout();
    assert!(!help.contains("[env:HICLI_ENV_EMPTY_ORIGIN"), "{help}");

    // A value that is not empty still falls back, and is named.
    std::env::set_var(ORIGIN, "manual");
    assert_eq!(
        handed(cli! { need }),
        Seen::Need(Origin("manual".to_string()))
    );
    std::env::set_var(FACTS, "x");
    assert_eq!(
        error_of(cli! { maybe }),
        "couldn't parse: `--facts` from `$HICLI_ENV_EMPTY_FACTS`: expected `replica` or `node`"
    );

    for var in [ORIGIN, NODE, FACTS] {
        std::env::remove_var(var);
    }
}
