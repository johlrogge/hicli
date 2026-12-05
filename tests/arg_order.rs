//! A command's parameter order (ADR-022): bpaf reads a command's options
//! before its positionals, and a derived argument type tells `#[command]`
//! which it has, so a positional before an option is a compile error
//! (`tests/ui/order_*.rs`). These are the orders that compile — and the
//! hand-written impl, which claims nothing and keeps the debug-build check
//! at fold time.

#![allow(missing_docs)]

use hicli::bpaf::{long, positional, Parser};
use hicli::{app, cli, command, App, Arg};

pub struct Ctx;

/// The event's name
#[derive(Debug, Clone, PartialEq, Arg)]
#[arg(positional = "NAME")]
pub struct Name(pub String);

/// Overwrite an existing event
#[derive(Debug, Clone, PartialEq, Arg)]
#[arg(long, short = 'f')]
pub struct Force(pub bool);

/// The new name
#[derive(Debug, Clone, PartialEq, Arg)]
#[arg(positional = "TO")]
pub struct To(pub String);

/// Options first, then a positional — a composite may hold both.
#[derive(Debug, Clone, PartialEq, Arg)]
pub struct Renaming {
    pub force: Force,
    pub name: Name,
}

/// create an event
#[command]
pub fn create(force: Force, name: Option<Name>, ctx: &Ctx) {
    let _ = (force, name, ctx);
}

/// rename an event
#[command]
pub fn rename(r: Renaming, to: To, ctx: &Ctx) {
    let _ = (r, to, ctx);
}

/// A positional written by hand: it claims nothing about its order.
#[derive(Debug, Clone)]
pub struct Raw(pub String);

impl Arg for Raw {
    fn parser() -> impl Parser<Self> {
        positional::<String>("RAW").map(Raw)
    }
}

/// An option written by hand.
#[derive(Debug, Clone)]
pub struct RawFlag(pub bool);

impl Arg for RawFlag {
    fn parser() -> impl Parser<Self> {
        long("raw-flag").switch().map(RawFlag)
    }
}

/// a hand-written positional before an option: compiles, as nothing claims
#[command]
pub fn unclaimed(raw: Raw, flag: Force, ctx: &Ctx) {
    let _ = (raw, flag, ctx);
}

/// a derived positional before a hand-written option: compiles too
#[command]
pub fn half_claimed(name: Name, flag: RawFlag, ctx: &Ctx) {
    let _ = (name, flag, ctx);
}

fn app() -> App<(), Ctx> {
    app! { globals: hicli::bpaf::pure(()), commands: [create, rename] }
}

#[test]
fn options_then_a_positional_parse() {
    let (_, inv) = app().parse(cli! { create -f summer }).expect("parses");
    assert_eq!(inv.path(), ["create"]);
    app()
        .parse(cli! { create })
        .expect("the positional is optional");
}

#[test]
fn a_composite_of_options_then_a_positional_before_a_positional_parses() {
    let (_, inv) = app()
        .parse(cli! { rename --force summer winter })
        .expect("parses");
    assert_eq!(inv.path(), ["rename"]);
}

// What the derive claims, checked where the compiler reads it.
const _: () = {
    assert!(<Name as Arg>::__POSITIONAL && !<Name as Arg>::__NAMED);
    assert!(<Force as Arg>::__NAMED && !<Force as Arg>::__POSITIONAL);
    assert!(<Renaming as Arg>::__POSITIONAL && <Renaming as Arg>::__NAMED);
    assert!(!<Raw as Arg>::__POSITIONAL && !<Raw as Arg>::__NAMED);
};

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "positional and command items")]
fn a_hand_written_positional_before_an_option_still_panics_at_fold() {
    let app: App<(), Ctx> = app! { globals: hicli::bpaf::pure(()), commands: [unclaimed] };
    let _ = app.parse(cli! { unclaimed x });
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "positional and command items")]
fn a_hand_written_option_after_a_positional_still_panics_at_fold() {
    let app: App<(), Ctx> = app! { globals: hicli::bpaf::pure(()), commands: [half_claimed] };
    let _ = app.parse(cli! { half-claimed x });
}
