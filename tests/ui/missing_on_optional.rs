//! An optional shape succeeds without its argument, so it is never missing.

use hicli::Arg;

/// A content hash
#[derive(Arg)]
#[arg(positional = "HASH", missing = "give a hash")]
pub struct Hash(Option<String>);

fn main() {}
