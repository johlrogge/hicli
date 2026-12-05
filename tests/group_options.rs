//! A group's options (ADR-020): `#[group(args = T)]` whose `T` has no
//! positional — a composed struct of options — is the group's options. They
//! are accepted anywhere after the group's name, received as the first
//! parameter of each `#[command(curried)]`, never by fixed siblings, and
//! listed under `Commands taking <T's usage>:`.
//!
//! Everything is in-process: `App::parse`, driven by `cli!`.

use std::cell::RefCell;

use hicli::{app, cli, command, group, App, Arg, Stop};

/// The shared context. Every command records what it received.
pub struct Ctx {
    ran: RefCell<Vec<String>>,
}

impl Ctx {
    fn new() -> Self {
        Ctx {
            ran: RefCell::new(Vec::new()),
        }
    }
}

/// Show what would change, change nothing
#[derive(Debug, Clone, PartialEq, Arg)]
#[arg(long = "dry-run")]
pub struct DryRun(pub bool);

/// How many levels to walk
#[derive(Debug, Clone, PartialEq, Arg)]
#[arg(long = "depth", metavar = "N")]
pub struct Depth(pub Option<u32>);

/// A track's id
#[derive(Debug, Clone, PartialEq, Arg)]
#[arg(positional = "ID")]
pub struct TrackId(pub String);

// Undocumented: no heading, which keeps the help predictable.
#[allow(missing_docs)]
#[derive(Debug, Clone, PartialEq, Arg)]
pub struct LibraryOpts {
    pub dry_run: DryRun,
    pub depth: Depth,
}

/// The library
#[group(args = LibraryOpts)]
pub mod library {
    use super::*;

    /// List the library's roots
    #[command]
    pub fn list(ctx: &Ctx) {
        ctx.ran.borrow_mut().push("list".to_string());
    }

    /// Sync the library
    #[command(curried)]
    pub fn sync(o: LibraryOpts, ctx: &Ctx) {
        ctx.ran.borrow_mut().push(format!("sync {o:?}"));
    }

    /// Single tracks
    #[group(curried = LibraryOpts)]
    pub mod track {
        use super::*;

        /// Delete a track
        #[command(curried)]
        pub fn delete(o: LibraryOpts, id: TrackId, ctx: &Ctx) {
            ctx.ran.borrow_mut().push(format!("delete {o:?} {id:?}"));
        }
    }
}

fn app() -> App<(), Ctx> {
    app! { globals: hicli::bpaf::pure(()), commands: [library] }
}

// --- seams ----------------------------------------------------------------------

/// Parse and run `args`; the command path and what ran.
fn ran(args: Vec<String>) -> (Vec<&'static str>, Vec<String>) {
    let (_, inv) = app()
        .parse(args.clone())
        .unwrap_or_else(|e| panic!("{args:?} did not parse: {e:?}"));
    let path = inv.path().to_vec();
    let ctx = Ctx::new();
    inv.run(&ctx).expect("the command runs");
    (path, ctx.ran.into_inner())
}

/// `app <args…>`'s usage error, which must exit 2.
fn error_of(args: Vec<String>) -> String {
    let e = app().parse(args).err().expect("a usage error");
    assert_eq!(e.exit_code(), 2);
    match e {
        Stop::Usage(e) => e.message(),
        Stop::Output(o) => panic!("not a usage error: {o:?}"),
    }
}

/// `app <args…>`'s help, which must exit 0.
fn help_of(args: Vec<String>) -> String {
    let e = app().parse(args).err().expect("--help short-circuits");
    assert_eq!(e.exit_code(), 0);
    e.unwrap_stdout()
}

fn both() -> LibraryOpts {
    LibraryOpts {
        dry_run: DryRun(true),
        depth: Depth(Some(3)),
    }
}

fn absent() -> LibraryOpts {
    LibraryOpts {
        dry_run: DryRun(false),
        depth: Depth(None),
    }
}

fn sync_with(o: LibraryOpts) -> Vec<String> {
    vec![format!("sync {o:?}")]
}

fn delete_with(o: LibraryOpts, id: &str) -> Vec<String> {
    vec![format!("delete {o:?} {:?}", TrackId(id.to_string()))]
}

// --- parsing --------------------------------------------------------------------

#[test]
fn options_before_the_command_reach_it() {
    let (path, ran) = ran(cli! { library --dry-run --depth 3 sync });
    assert_eq!(path, ["library", "sync"]);
    assert_eq!(ran, sync_with(both()));
}

#[test]
fn options_after_the_command_reach_it() {
    let (_, ran) = ran(cli! { library sync --dry-run --depth 3 });
    assert_eq!(ran, sync_with(both()));
}

#[test]
fn options_on_both_sides_of_the_command_reach_it() {
    let (_, ran) = ran(cli! { library --depth 3 sync --dry-run });
    assert_eq!(ran, sync_with(both()));
}

#[test]
fn absent_options_are_their_defaults() {
    let (_, ran) = ran(cli! { library sync });
    assert_eq!(ran, sync_with(absent()));
}

#[test]
fn a_nested_curried_group_receives_the_options_at_any_depth() {
    let dry = LibraryOpts {
        dry_run: DryRun(true),
        depth: Depth(None),
    };
    let (_, after) = ran(cli! { library track delete abc --dry-run });
    assert_eq!(after, delete_with(dry.clone(), "abc"));
    let (_, before) = ran(cli! { library --dry-run track delete abc });
    assert_eq!(before, delete_with(dry, "abc"));
    let (_, none) = ran(cli! { library track delete abc });
    assert_eq!(none, delete_with(absent(), "abc"));
}

// --- errors ---------------------------------------------------------------------

#[test]
fn a_fixed_sibling_rejects_an_option_after_it_in_bpafs_words() {
    assert_eq!(
        error_of(cli! { library list --dry-run }),
        "`--dry-run` is not expected in this context"
    );
}

#[test]
fn a_fixed_sibling_after_the_options_says_it_does_not_take_them() {
    assert_eq!(
        error_of(cli! { library --dry-run list }),
        "`library list` does not accept `[--dry-run] [--depth=N]`"
    );
}

#[test]
fn options_before_the_group_are_not_its_options() {
    assert_eq!(
        error_of(cli! { --dry-run library sync }),
        "flag `--dry-run` is not valid in this context, did you mean to pass it to command `library`?"
    );
}

#[test]
fn a_missing_command_names_the_group() {
    let expected = "expected a command after `library`: `list`, `sync` or `track`";
    assert_eq!(error_of(cli! { library }), expected);
    assert_eq!(error_of(cli! { library --dry-run }), expected);
}

#[test]
fn a_typo_after_an_options_value_is_the_typo_not_the_value() {
    assert_eq!(
        error_of(cli! { library --depth 3 snyc }),
        "no such command after `library`: `snyc`, did you mean `sync`?"
    );
}

#[test]
fn an_unknown_command_lists_the_commands() {
    assert_eq!(
        error_of(cli! { library frobnicate }),
        "no such command after `library`: `frobnicate`, expected `list`, `sync` or `track`"
    );
}

// --- help -----------------------------------------------------------------------

#[test]
fn the_groups_help_lists_its_commands_as_taking_the_options() {
    let help = help_of(cli! { library --help });
    assert!(
        help.contains("Commands taking [--dry-run] [--depth=N]:\n"),
        "{help}"
    );
    assert!(!help.contains("Commands for"), "{help}");
    assert_eq!(
        help,
        "The library\n\
         \n\
         Usage: library (COMMAND ... | [--dry-run] [--depth=N] COMMAND ...)\n\
         \n\
         Commands taking [--dry-run] [--depth=N]:\n\
         \x20   sync           Sync the library\n\
         \x20   track          Single tracks\n\
         \n\
         Available options:\n\
         \x20       --dry-run  Show what would change, change nothing\n\
         \x20       --depth=N  How many levels to walk\n\
         \x20   -h, --help     Prints help information\n\
         \n\
         Available commands:\n\
         \x20   list           List the library's roots\n"
    );
    // The README shows it under a binary's name.
    let named = app()
        .bin_name("playr")
        .parse(cli! { library --help })
        .err()
        .expect("--help short-circuits")
        .unwrap_stdout();
    assert_eq!(
        named,
        help.replace("Usage: library", "Usage: playr library")
    );
}

// --- options with both names (#45) ------------------------------------------------

/// Delete without asking
#[derive(Debug, Clone, PartialEq, Arg)]
#[arg(long = "force", short = 'f')]
pub struct Force(pub bool);

/// Keep this many
#[derive(Debug, Clone, PartialEq, Arg)]
#[arg(long = "keep", short = 'k', metavar = "N")]
pub struct Keep(pub Option<u32>);

#[allow(missing_docs)]
#[derive(Debug, Clone, PartialEq, Arg)]
pub struct ArchiveOpts {
    pub force: Force,
    pub keep: Keep,
}

/// The archive
#[group(args = ArchiveOpts)]
pub mod archive {
    use super::*;

    /// List the archive
    #[command]
    pub fn list(ctx: &Ctx) {
        let _ = ctx;
    }

    /// Empty the archive
    #[command(curried)]
    pub fn empty(o: ArchiveOpts, ctx: &Ctx) {
        let _ = (o, ctx);
    }
}

#[test]
fn both_named_group_options_are_bracketed_once_by_their_long_names() {
    let a = || -> App<(), Ctx> {
        app! { globals: hicli::bpaf::pure(()), commands: [archive] }
    };
    let e = a()
        .parse(cli! { archive -f list })
        .err()
        .expect("a usage error");
    assert_eq!(e.exit_code(), 2);
    assert_eq!(
        e.into_bpaf().unwrap_stderr(),
        "`archive list` does not accept `[--force] [--keep=N]`"
    );
    let help = a()
        .parse(cli! { archive --help })
        .err()
        .expect("help")
        .unwrap_stdout();
    assert!(
        help.contains("Commands taking [--force] [--keep=N]:\n"),
        "{help}"
    );
}

#[test]
fn a_commands_usage_line_names_the_options_after_the_group() {
    let help = help_of(cli! { library sync --help });
    assert!(
        help.contains("Usage: library [--dry-run] [--depth=N] sync"),
        "{help}"
    );
}
