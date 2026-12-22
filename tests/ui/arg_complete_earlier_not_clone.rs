//! Only a `Clone` argument type is recorded, so only one can be read by a
//! completer: `Node` is not `Clone`.

use hicli::{Arg, Candidate};

/// The node to run on
#[derive(Arg)]
#[arg(long = "node", metavar = "NODE")]
pub struct Node(String);

fn tracks(_: &str, _node: Option<&Node>) -> Vec<Candidate> {
    Vec::new()
}

/// A track
#[derive(Arg)]
#[arg(positional = "TRACK", complete = tracks)]
pub struct Track(String);

fn main() {}
