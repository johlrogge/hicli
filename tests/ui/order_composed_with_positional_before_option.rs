//! A composed struct claims a positional when any of its fields does, so a
//! `Renaming { force, name }` parameter before the option `Limit` is refused:
//! `name`'s positional would come before `--limit`.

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

/// At most this many
#[derive(Debug, Clone, Arg)]
#[arg(long, metavar = "N")]
pub struct Limit(pub u32);

#[derive(Debug, Clone, Arg)]
pub struct Renaming {
    pub force: Force,
    pub name: Name,
}

/// rename events
#[command]
fn rename(r: Renaming, limit: Limit, ctx: &Ctx) {
    let _ = (r, limit, ctx);
}

fn main() {}
