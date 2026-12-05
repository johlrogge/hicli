//! A composed struct has no one argument to be missing: each field's type
//! says its own.

use hicli::Arg;

/// A content hash
#[derive(Arg)]
#[arg(positional = "HASH")]
pub struct Hash(String);

/// What to play
#[derive(Arg)]
#[arg(missing = "give a hash")]
pub struct Play {
    hash: Hash,
}

fn main() {}
