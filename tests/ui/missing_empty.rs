//! An empty hint says nothing.

use hicli::Arg;

/// A content hash
#[derive(Arg)]
#[arg(positional = "HASH", missing = "")]
pub struct Hash(String);

fn main() {}
