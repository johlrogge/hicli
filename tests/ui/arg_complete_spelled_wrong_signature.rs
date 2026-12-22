//! A two-argument completer's second argument is an earlier argument as
//! `Option<&D>`, not another word.

use hicli::{Arg, Candidate};

fn tracks(_: &str, _node: &str) -> Vec<Candidate> {
    Vec::new()
}

/// A track
#[derive(Arg)]
#[arg(positional = "TRACK", complete = tracks)]
pub struct Track(String);

fn main() {}
