//! A switch is never absent — it is `false` — so it has nothing to hint.

use hicli::Arg;

/// Print more
#[derive(Arg)]
#[arg(long = "verbose", missing = "say --verbose")]
pub struct Verbose(bool);

fn main() {}
