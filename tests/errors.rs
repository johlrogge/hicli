//! ADR-021: a parse stops with what it knows. A usage error from
//! `App::parse` is a `Stop::Usage(UsageError)` carrying bpaf's message as it
//! came, the command the parse reached and its usage line (#34), and hicli's
//! `did you mean` wherever bpaf said nothing (#15). Help, version and
//! completion are `Stop::Output`, bpaf's own.
//!
//! The exact rendered usage-line assertions live here; elsewhere tests assert
//! `UsageError::message()`.

use hicli::bpaf::{construct, pure, Parser};
use hicli::{cli, command, group, App, Arg, Stop, UsageError};

/// The shared context: nothing here runs a command.
pub struct Ctx;

/// The `missing` hint on `Hash`.
const HASH_HINT: &str = "`-` reads hashes from stdin, e.g. piped from `mdma search`";

/// A content hash
#[derive(Debug, Clone, Arg)]
#[arg(
    positional = "HASH",
    missing = "`-` reads hashes from stdin, e.g. piped from `mdma search`"
)]
pub struct Hash(pub String);

/// How many recent plays
#[derive(Debug, Clone, Arg)]
#[arg(
    long = "recent",
    metavar = "N",
    missing = "give how many plays to show"
)]
pub struct Recent(pub u32);

/// Which plays
#[derive(Debug, Clone)]
pub enum Which {
    /// By hash.
    Hash(Hash),
    /// The most recent.
    Recent(Recent),
}

impl Arg for Which {
    fn parser() -> impl Parser<Self> {
        let hash = <Hash as Arg>::parser().map(Which::Hash);
        let recent = <Recent as Arg>::parser().map(Which::Recent);
        construct!([hash, recent])
    }
}

/// play a track
#[command]
pub fn play(hash: Hash, ctx: &Ctx) {
    let _ = (hash, ctx);
}

/// show plays
#[command]
pub fn plays(which: Which, ctx: &Ctx) {
    let _ = (which, ctx);
}

// Named `recent` by the attribute: `#[derive(Arg)]` on `Recent` already wrote
// a `fn recent()`.
/// recent plays
#[command(name = "recent")]
pub fn recent_plays(r: Recent, ctx: &Ctx) {
    let _ = (r, ctx);
}

/// maybe a track
#[command]
pub fn maybe(h: Option<Hash>, ctx: &Ctx) {
    let _ = (h, ctx);
}

/// the queue
#[group]
pub mod queue {
    use super::*;

    /// add a track
    #[command]
    pub fn add(hash: Hash, ctx: &Ctx) {
        let _ = (hash, ctx);
    }

    /// remove a track
    #[command(alias = "del")]
    pub fn rm(hash: Hash, ctx: &Ctx) {
        let _ = (hash, ctx);
    }

    /// wipe quietly
    #[command(hide)]
    pub fn wipe(ctx: &Ctx) {
        let _ = ctx;
    }
}

fn app() -> App<(), Ctx> {
    hicli::app! { globals: pure(()), commands: [play, plays, recent_plays, maybe, queue] }
        .bin_name("mdma")
}

fn usage_error(args: Vec<String>) -> UsageError {
    match app().parse(args) {
        Err(Stop::Usage(e)) => e,
        Err(Stop::Output(o)) => panic!("expected a usage error, got output: {o:?}"),
        Ok(_) => panic!("expected a usage error, got a parse"),
    }
}

// --- #34: the usage line of the command the parse reached ---------------------

#[test]
fn a_missing_positional_shows_the_command_usage() {
    let e = usage_error(cli! { play });
    assert_eq!(
        e.to_string(),
        "expected `HASH`, pass `--help` for usage information\n\
         `-` reads hashes from stdin, e.g. piped from `mdma search`\n\n\
         Usage: mdma play HASH"
    );
    assert_eq!(
        e.message(),
        "expected `HASH`, pass `--help` for usage information"
    );
    assert_eq!(e.command(), ["play"]);
    assert_eq!(e.usage(), "Usage: mdma play HASH");
    assert_eq!(e.hints(), [HASH_HINT]);
    assert_eq!(e.suggestion(), None);
}

#[test]
fn the_original_is_bpafs_untouched() {
    let e = usage_error(cli! { play });
    let message = e.message();
    assert_eq!(e.as_bpaf().clone().unwrap_stderr(), message);
    assert_eq!(e.into_bpaf().unwrap_stderr(), message);
    let stop = app().parse(cli! { play }).err().expect("a usage error");
    assert_eq!(stop.into_bpaf().unwrap_stderr(), message);
}

#[test]
fn unwrap_stderr_is_the_rendered_error() {
    let e = usage_error(cli! { play });
    let stop = app().parse(cli! { play }).err().expect("a usage error");
    assert_eq!(stop.unwrap_stderr(), e.to_string());
}

#[test]
fn an_alias_shows_the_canonical_command() {
    let e = usage_error(cli! { queue del });
    assert_eq!(e.command(), ["queue", "rm"]);
    assert_eq!(e.usage(), "Usage: mdma queue rm HASH");
}

#[test]
fn a_group_level_error_names_the_group() {
    let e = usage_error(cli! { queue wipf });
    assert_eq!(e.command(), ["queue"]);
    assert_eq!(
        e.to_string(),
        "expected `COMMAND ...`, got `wipf`. Pass `--help` for usage information\n\n\
         Usage: mdma queue COMMAND ..."
    );
    // The hidden `wipe` is never offered.
    assert_eq!(e.suggestion(), None);
}

#[test]
fn a_top_level_error_names_no_command() {
    let e = usage_error(cli! { pla });
    assert!(e.command().is_empty(), "{:?}", e.command());
    assert_eq!(e.usage(), "Usage: mdma COMMAND ...");
    let text = e.to_string();
    assert_eq!(text.matches("did you mean `play`?").count(), 1, "{text}");
    // bpaf, pinned: bpaf suggests here itself, so hicli adds no line.
    assert_eq!(e.suggestion(), None);
    assert_eq!(
        text,
        "no such command or positional: `pla`, did you mean `play`?\n\nUsage: mdma COMMAND ..."
    );
}

#[test]
fn without_bin_name_the_usage_has_no_program() {
    let app: App<(), Ctx> = hicli::app! { globals: pure(()), commands: [play] };
    let Err(Stop::Usage(e)) = app.parse(cli! { play }) else {
        panic!("a usage error")
    };
    assert_eq!(e.usage(), "Usage: play HASH");
}

#[test]
fn a_composed_alternative_shows_its_usage() {
    let e = usage_error(cli! { plays });
    assert_eq!(e.command(), ["plays"]);
    assert_eq!(e.usage(), "Usage: mdma plays (HASH | --recent=N)");
}

#[test]
fn optional_and_alternative_commands_parse() {
    assert!(app().parse(cli! { plays abc }).is_ok());
    assert!(app().parse(cli! { plays --recent 3 }).is_ok());
    assert!(app().parse(cli! { maybe }).is_ok());
}

#[test]
fn help_is_output_not_an_error() {
    let stop = app()
        .parse(cli! { play --help })
        .err()
        .expect("--help short-circuits");
    assert!(matches!(stop, Stop::Output(_)), "{stop:?}");
    assert_eq!(stop.exit_code(), 0);
    let out = stop.unwrap_stdout();
    assert_eq!(out.matches("Usage: mdma play HASH").count(), 1, "{out}");
}

#[test]
fn version_and_completion_are_output() {
    let version = app()
        .version("1.0.0")
        .parse(cli! { --version })
        .err()
        .expect("--version short-circuits");
    assert!(matches!(version, Stop::Output(_)), "{version:?}");
    let completion = app()
        .parse(cli! { "--bpaf-complete-rev=1" pl })
        .err()
        .expect("completion short-circuits");
    assert!(matches!(completion, Stop::Output(_)), "{completion:?}");
    assert_eq!(completion.exit_code(), 0);
}

#[test]
fn exit_codes() {
    assert_eq!(app().run_with_args(cli! { queue wipf }, |()| Ok(Ctx)), 2);
    assert_eq!(app().run_with_args(cli! { play --help }, |()| Ok(Ctx)), 0);
    assert_eq!(app().run_with_args(cli! { play abc }, |()| Ok(Ctx)), 0);
}

// --- #15: hicli's `did you mean` at every plain-group level -------------------

#[test]
fn a_short_typo_in_a_group_is_answered() {
    let e = usage_error(cli! { queue r });
    assert_eq!(e.suggestion(), Some("rm"));
    assert_eq!(
        e.to_string(),
        "expected `COMMAND ...`, got `r`. Pass `--help` for usage information\n\
         did you mean `rm`?\n\nUsage: mdma queue COMMAND ..."
    );
}

#[test]
fn an_alias_or_a_hidden_name_typed_exactly_gets_no_suggestion() {
    // `del` and `wipe` parse; their errors are their own.
    assert_eq!(usage_error(cli! { queue del }).suggestion(), None);
    assert!(app().parse(cli! { queue wipe }).is_ok());
    assert_eq!(usage_error(cli! { queue wipe extra }).suggestion(), None);
}

#[test]
fn a_typo_of_a_hidden_name_gets_no_suggestion() {
    assert_eq!(usage_error(cli! { queue wipf }).suggestion(), None);
}

#[test]
fn bpafs_own_suggestion_is_kept_and_not_doubled() {
    let e = usage_error(cli! { queue ad });
    assert_eq!(e.suggestion(), None);
    let text = e.to_string();
    assert_eq!(
        text.to_lowercase().matches("did you mean").count(),
        1,
        "{text}"
    );
}

#[test]
fn a_leafs_error_gets_no_group_suggestion() {
    let e = usage_error(cli! { queue rm });
    assert_eq!(e.command(), ["queue", "rm"]);
    assert_eq!(e.suggestion(), None);
}

// --- #35: `missing = "…"`, applied by the App after the parse -----------------

#[test]
fn a_missing_option_gets_its_hint() {
    let e = usage_error(cli! { recent });
    assert_eq!(e.hints(), ["give how many plays to show"]);
    assert_eq!(
        e.to_string(),
        "expected `--recent=N`, pass `--help` for usage information\n\
         give how many plays to show\n\nUsage: mdma recent --recent=N"
    );
}

#[test]
fn an_alternation_gets_every_named_branchs_hint() {
    let e = usage_error(cli! { plays });
    assert_eq!(e.hints(), [HASH_HINT, "give how many plays to show"]);
    assert_eq!(
        e.to_string(),
        "expected `HASH` or `--recent=N`, pass `--help` for usage information\n\
         `-` reads hashes from stdin, e.g. piped from `mdma search`\n\
         give how many plays to show\n\n\
         Usage: mdma plays (HASH | --recent=N)"
    );
}

#[test]
fn a_hinted_type_still_parses_every_branch() {
    let Ok(((), plays)) = app().parse(cli! { plays abc }) else {
        panic!("parses")
    };
    assert_eq!(plays.path(), ["plays"]);
    assert!(app().parse(cli! { plays --recent 3 }).is_ok());
    // An optional parameter over a hinted type is `None` when absent.
    assert!(app().parse(cli! { maybe }).is_ok());
}

#[test]
fn a_hint_does_not_change_help() {
    let out = app()
        .parse(cli! { play --help })
        .err()
        .expect("--help short-circuits")
        .unwrap_stdout();
    assert!(out.contains("Usage: mdma play HASH\n"), "{out}");
    assert!(!out.contains("[HASH]"), "{out}");
    assert!(!out.contains("stdin"), "{out}");
}

#[test]
fn a_rejected_value_gets_no_hint() {
    let e = usage_error(cli! { recent --recent many });
    assert!(e.hints().is_empty(), "{:?}", e.hints());
    assert!(e.message().starts_with("couldn't parse"), "{}", e.message());
}

#[test]
fn hints_do_not_leak_between_parses() {
    // The first parse records `Hash`'s hint; the second never evaluates it.
    let _ = usage_error(cli! { play });
    let e = usage_error(cli! { queue wipf });
    assert!(e.hints().is_empty(), "{:?}", e.hints());
    // … nor through a run.
    assert_eq!(app().run_with_args(cli! { play }, |()| Ok(Ctx)), 2);
    let e = usage_error(cli! { recent });
    assert_eq!(e.hints(), ["give how many plays to show"]);
}

#[test]
fn a_types_parser_alone_shows_no_hint() {
    // The hint belongs to the App: bpaf's message, untouched.
    let e = <Hash as Arg>::parser()
        .to_options()
        .run_inner(&[] as &[&str])
        .expect_err("missing")
        .unwrap_stderr();
    assert_eq!(e, "expected `HASH`, pass `--help` for usage information");
}

// --- a characterization of mdma-cli's two examples (#15) ----------------------

/// mdma's `playlist` group: `get`, `list`.
#[group]
pub mod playlist {
    use super::*;

    /// show a playlist
    #[command]
    pub fn get(ctx: &Ctx) {
        let _ = ctx;
    }

    /// list playlists
    #[command]
    pub fn list(ctx: &Ctx) {
        let _ = ctx;
    }
}

/// A source's name
#[derive(Debug, Clone, Arg)]
#[arg(positional = "SOURCE-NAME")]
pub struct SourceName(pub String);

/// mdma's `source` group: a curried `sync`.
#[group(args = SourceName)]
pub mod source {
    use super::*;

    /// sync a source
    #[command(curried)]
    pub fn sync(name: SourceName, ctx: &Ctx) {
        let _ = (name, ctx);
    }
}

fn mdma() -> App<(), Ctx> {
    hicli::app! { globals: pure(()), commands: [playlist, source] }.bin_name("mdma")
}

fn mdma_error(args: Vec<String>) -> UsageError {
    match mdma().parse(args) {
        Err(Stop::Usage(e)) => e,
        _ => panic!("expected a usage error"),
    }
}

#[test]
fn mdma_playlist_gte_is_answered_by_bpaf() {
    let e = mdma_error(cli! { playlist gte });
    assert_eq!(e.suggestion(), None);
    assert_eq!(e.command(), ["playlist"]);
    let text = e.to_string();
    assert_eq!(
        text.to_lowercase().matches("did you mean").count(),
        1,
        "{text}"
    );
    assert!(text.contains("`get`"), "{text}");
}

#[test]
fn mdma_source_bandcamp_snyc_is_answered_by_its_curried_group() {
    let e = mdma_error(cli! { source bandcamp snyc });
    assert_eq!(e.suggestion(), None);
    assert_eq!(
        e.message(),
        "no such command after `bandcamp`: `snyc`, did you mean `sync`?"
    );
    assert_eq!(e.command(), ["source"]);
    assert_eq!(e.usage(), "Usage: mdma source SOURCE-NAME COMMAND ...");
}
