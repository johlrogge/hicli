//! An optional positional is still a positional: `Option<Name>` before the
//! option `Force` is refused like `Name` before it.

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
fn create(name: Option<Name>, force: Force, ctx: &Ctx) {
    let _ = (name, force, ctx);
}

fn main() {}
