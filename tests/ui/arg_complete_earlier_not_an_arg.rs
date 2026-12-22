//! A completer reads an earlier *argument type*: `Option<&String>` names no
//! argument, so there is nothing it could have been given.

use hicli::{Arg, Candidate};

fn tracks(_: &str, _node: Option<&String>) -> Vec<Candidate> {
    Vec::new()
}

/// A track
#[derive(Arg)]
#[arg(positional = "TRACK", complete = tracks)]
pub struct Track(String);

fn main() {}
