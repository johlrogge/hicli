//! `missing` takes a string literal, and nothing else.

use hicli::Arg;

const HINT: &str = "give a hash";

/// A content hash
#[derive(Arg)]
#[arg(positional = "HASH", missing = HINT)]
pub struct Hash(String);

fn main() {}
