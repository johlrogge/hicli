//! A composed struct asserts its own field order: `name` takes a positional
//! and the option `force` comes after it, so the derive refuses it, pointing
//! at `Force`, the field to move.

use hicli::Arg;

/// The event's name
#[derive(Debug, Clone, Arg)]
#[arg(positional = "NAME")]
pub struct Name(pub String);

/// Overwrite an existing event
#[derive(Debug, Clone, Arg)]
#[arg(long, short = 'f')]
pub struct Force(pub bool);

#[derive(Debug, Clone, Arg)]
pub struct Rename {
    pub name: Name,
    pub force: Force,
}

fn main() {}
