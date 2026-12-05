//! bpaf reads a command's options before its positionals, and checks it only
//! when help renders. `name` takes a positional and `force` is an option
//! after it, so the order assertion beside the handle refuses it, pointing at
//! `Force`, the parameter to move.

use hicli::{command, Arg};

pub struct Ctx;

/// The event's name
#[derive(Debug, Clone, Arg)]
#[arg(positional = "NAME")]
pub struct Name(pub String);

/// Overwrite an existing event
#[derive(Debug, Clone, Arg)]
#[arg(long, short = 'f')]
pub struct Force(pub bool);

/// create an event
#[command]
fn create(name: Name, force: Force, ctx: &Ctx) {
    let _ = (name, force, ctx);
}

fn main() {}
