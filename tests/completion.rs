//! Completion, end to end: from `#[arg(complete = …)]` on a type, through
//! `#[command]`, to the candidate values a shell would be offered.
//!
//! Everything here runs in-process through [`App::complete`], which pins
//! `bpaf`'s revision-1 wire protocol — revision 2 asked for through `run_inner`
//! terminates the process, which would take the test runner with it.
//!
//! The claim under test is **inheritance**: `Id` says once how it completes, and
//! every command that takes an `Id` gets it, with nothing written at the
//! command. The two commands below are deliberately identical in that respect
//! and differ only in name.

use hicli::bpaf::{long, positional, pure, Bpaf, Parser};
use hicli::{app, cli, command, earlier, group, remember, App, Arg, Candidate};

/// The shared context: nothing here runs a command, only parses and completes.
pub struct Ctx;

/// An event id.
#[derive(Debug, Clone, Bpaf, Arg)]
#[arg(complete = complete_ids)]
pub struct Id(#[bpaf(positional("ID"))] String);

/// The ids on offer, filtered by what has been typed so far.
///
/// The filtering is the completer's job: `bpaf` passes this output through
/// unchanged (it prefix-filters only the flag names it derives itself), so a
/// completer that ignores `typed` offers everything at every keystroke.
fn complete_ids(typed: &Id) -> Vec<Candidate> {
    ["alice", "alfred", "bo"]
        .iter()
        .filter(|c| c.starts_with(typed.0.as_str()))
        .map(|c| ((*c).to_string(), Some("a person".to_string())))
        .collect()
}

/// A directory, completed by the shell itself.
#[derive(Debug, Clone, Bpaf, Arg)]
#[arg(complete = dirs)]
pub struct Home(#[bpaf(positional("DIR"))] String);

/// show a person
#[command]
pub fn show(id: Id, ctx: &Ctx) {
    let _ = (id, ctx);
}

// Nothing below mentions ids, candidates or completion — which is the point.
/// greet a person
#[command]
pub fn greet(id: Id, ctx: &Ctx) {
    let _ = (id, ctx);
}

/// store things somewhere
#[command]
pub fn store(home: Home, ctx: &Ctx) {
    let _ = (home.0, ctx);
}

/// The whole tree.
fn app() -> App<(), Ctx> {
    app! {
        globals: pure(()),
        commands: [show, greet, store],
    }
}

#[test]
fn a_partial_word_offers_what_matches_it() {
    assert_eq!(app().complete(cli! { show al }), ["alice", "alfred"]);
}

#[test]
fn a_word_that_matches_nothing_offers_nothing() {
    let none: [&str; 0] = [];
    assert_eq!(app().complete(cli! { show zz }), none);
}

#[test]
fn the_empty_word_offers_everything() {
    // A newtype over `String` parses the empty word, so the completer runs from
    // the first keystroke — a newtype over `u64` would not, and the first TAB
    // would yield nothing.
    assert_eq!(app().complete(cli! { show "" }), ["alice", "alfred", "bo"]);
}

#[test]
fn a_second_command_taking_the_same_type_completes_identically() {
    // `greet` declares no completion of its own. The candidates travel with
    // `Id`, so a command written tomorrow inherits them too.
    assert_eq!(
        app().complete(cli! { greet al }),
        app().complete(cli! { show al })
    );
    assert_eq!(app().complete(cli! { greet al }), ["alice", "alfred"]);
}

#[test]
fn a_shell_directive_parses_normally_and_reports_no_values() {
    // `complete = dirs` is an instruction to the shell, not a list of values,
    // and revision 1 of the wire protocol cannot express one — so there is
    // nothing for `App::complete` to report and an empty result here means
    // "the shell's job", not "nothing applicable". What is assertable is that
    // attaching it left the parser alone.
    let (_g, invocation) = app().parse(cli! { store src }).expect("parses");
    assert_eq!(invocation.path(), ["store"]);

    let none: [&str; 0] = [];
    assert_eq!(app().complete(cli! { store "" }), none);
}

// --- a completer reads an earlier argument (#13) -------------------------------
//
// The types below are hand-written: each records its value with `remember`,
// and each completer reads one back with `earlier`. What a completer is shown
// is what the parse it runs in gave it, and nothing else.

/// The node to run on: a global.
#[derive(Debug, Clone)]
pub struct Node(String);

impl Arg for Node {
    fn parser() -> impl Parser<Self> {
        remember(long("node").argument::<String>("NODE").map(Node))
    }
}

/// `names` filtered by `typed`, as candidates.
fn offer(names: &[&str], typed: &str) -> Vec<Candidate> {
    names
        .iter()
        .filter(|n| n.starts_with(typed))
        .map(|n| ((*n).to_string(), None))
        .collect()
}

/// A job, completed from the jobs on the node given earlier: `none` when no
/// node was.
pub struct Job(String);

impl Arg for Job {
    fn parser() -> impl Parser<Self> {
        positional::<String>("JOB")
            .complete(|typed: &String| {
                earlier(|node: Option<&Node>| match node.map(|n| n.0.as_str()) {
                    Some("prod") => offer(&["backup", "billing"], typed),
                    Some(_) => offer(&["build"], typed),
                    None => offer(&["none"], typed),
                })
            })
            .map(Job)
    }
}

/// show a job
#[command]
pub fn job(job: Job, ctx: &Ctx) {
    let _ = (job.0, ctx);
}

/// The tree, with `--node` optional.
fn node_app() -> App<Option<Node>, Ctx> {
    app! {
        globals: <Node as Arg>::parser().optional(),
        commands: [job],
    }
}

/// The tree, with `--node` required.
fn required_node_app() -> App<Node, Ctx> {
    app! {
        globals: <Node as Arg>::parser(),
        commands: [job],
    }
}

#[test]
fn a_completer_reads_a_global_given_before_the_command() {
    assert_eq!(
        node_app().complete(cli! { --node prod job "" }),
        ["backup", "billing"]
    );
    assert_eq!(node_app().complete(cli! { --node dev job "" }), ["build"]);
}

#[test]
fn a_global_left_out_is_none() {
    assert_eq!(node_app().complete(cli! { job "" }), ["none"]);
}

#[test]
fn a_required_global_left_out_still_completes_with_none() {
    // The globals fail, and bpaf evaluates the command regardless.
    assert_eq!(required_node_app().complete(cli! { job "" }), ["none"]);
}

#[test]
fn nothing_leaks_from_one_parse_into_the_next() {
    assert_eq!(
        node_app().complete(cli! { --node prod job b }),
        ["backup", "billing"]
    );
    assert_eq!(node_app().complete(cli! { job "" }), ["none"]);
    // A parse forgets too, not only a completion.
    node_app()
        .parse(cli! { --node prod job x })
        .expect("parses");
    assert_eq!(node_app().complete(cli! { job "" }), ["none"]);
    assert!(earlier(|n: Option<&Node>| n.is_none()), "forgotten after");
}

#[test]
fn a_parse_starts_with_nothing_remembered() {
    // A parser run outside an App records, and nothing clears it after …
    <Node as Arg>::parser()
        .to_options()
        .run_inner(&["--node", "prod"][..])
        .expect("parses");
    assert!(earlier(|n: Option<&Node>| n.is_some()), "recorded outside");
    // … so the App's parse forgets it before it starts, …
    assert_eq!(node_app().complete(cli! { job "" }), ["none"]);
    // … also when the App is turned into a raw bpaf parser.
    <Node as Arg>::parser()
        .to_options()
        .run_inner(&["--node", "prod"][..])
        .expect("parses");
    node_app()
        .into_parser()
        .run_inner(&["job", "x"][..])
        .expect("parses");
    assert!(earlier(|n: Option<&Node>| n.is_none()), "reset at the head");
}

/// A bucket: a positional, recorded.
#[derive(Debug, Clone)]
pub struct Bucket(String);

impl Arg for Bucket {
    fn parser() -> impl Parser<Self> {
        remember(positional::<String>("BUCKET").map(Bucket))
    }
}

/// A key, completed from the bucket before it.
pub struct Key(String);

impl Arg for Key {
    fn parser() -> impl Parser<Self> {
        positional::<String>("KEY")
            .complete(|typed: &String| {
                earlier(
                    |bucket: Option<&Bucket>| match bucket.map(|b| b.0.as_str()) {
                        Some("photos") => offer(&["cat.jpg", "dog.jpg"], typed),
                        Some(_) => offer(&["readme"], typed),
                        None => offer(&["none"], typed),
                    },
                )
            })
            .map(Key)
    }
}

/// fetch a key from a bucket
#[command]
pub fn fetch(bucket: Bucket, key: Key, ctx: &Ctx) {
    let _ = (bucket.0, key.0, ctx);
}

#[test]
fn a_completer_reads_an_earlier_positional_of_the_same_command() {
    let app = || -> App<(), Ctx> {
        app! { globals: pure(()), commands: [fetch] }
    };
    assert_eq!(
        app().complete(cli! { fetch photos "" }),
        ["cat.jpg", "dog.jpg"]
    );
    assert_eq!(app().complete(cli! { fetch docs "" }), ["readme"]);
}

/// A site: a curried group's value, recorded.
#[derive(Debug, Clone)]
pub struct Site(String);

impl Arg for Site {
    fn parser() -> impl Parser<Self> {
        remember(positional::<String>("SITE").map(Site))
    }
}

/// A page, completed from the site the group was given.
pub struct Page(String);

impl Arg for Page {
    fn parser() -> impl Parser<Self> {
        positional::<String>("PAGE")
            .complete(|typed: &String| {
                earlier(|site: Option<&Site>| match site.map(|s| s.0.as_str()) {
                    Some("blog") => offer(&["about", "archive"], typed),
                    Some(_) => offer(&["index"], typed),
                    None => offer(&["none"], typed),
                })
            })
            .map(Page)
    }
}

/// The sites
#[group(args = Site)]
pub mod sites {
    use super::*;

    /// Open a page of a site
    #[command(curried)]
    pub fn open(site: Site, page: Page, ctx: &Ctx) {
        let _ = (site.0, page.0, ctx);
    }
}

#[test]
fn a_completer_reads_its_curried_groups_value() {
    let app = || -> App<(), Ctx> {
        app! { globals: pure(()), commands: [sites] }
    };
    assert_eq!(
        app().complete(cli! { sites blog open a }),
        ["about", "archive"]
    );
    assert_eq!(app().complete(cli! { sites shop open "" }), ["index"]);
}

// --- the derive records, and a spelled completer reads (#13, #47, ADR-024) ----
//
// mdma's shape: `--node` is a spelled option inside the composed globals, and
// a spelled positional's `complete = f` takes the node as `Option<&Node>`.
// Nothing here is hand-written: the derive records, the completer names a type.

mod derived {
    use hicli::bpaf::{pure, Parser};
    use hicli::{app, cli, command, App, Arg};

    pub struct Ctx;

    /// The node to run on
    #[derive(Debug, Clone, Arg)]
    #[arg(long = "node", metavar = "NODE")]
    pub struct Node(String);

    /// Global options
    #[derive(Debug, Clone, Arg)]
    pub struct Globals {
        node: Option<Node>,
    }

    /// The tracks on the node given before this word, or `none`.
    fn tracks(word: &str, node: Option<&Node>) -> Vec<(String, Option<String>)> {
        let names: &[&str] = match node.map(|n| n.0.as_str()) {
            Some("a") => &["alpha", "anthem"],
            Some(_) => &["blues"],
            None => &["none"],
        };
        names
            .iter()
            .filter(|n| n.starts_with(word))
            .map(|n| ((*n).to_string(), Some("a track".to_string())))
            .collect()
    }

    /// A track
    #[derive(Debug, Arg)]
    #[arg(positional = "TRACK", complete = tracks)]
    pub struct Track(String);

    /// The albums for the globals as a whole: `unparsed` when they did not
    /// parse, else the node's.
    fn albums(_: &str, globals: Option<&Globals>) -> Vec<(&'static str, Option<&'static str>)> {
        let album = match globals.map(|g| g.node.as_ref().map(|n| n.0.as_str())) {
            None => "unparsed",
            Some(None) => "no-node",
            Some(Some("a")) => "a-side",
            Some(Some(_)) => "other",
        };
        vec![(album, None)]
    }

    /// An album
    #[derive(Debug, Arg)]
    #[arg(positional = "ALBUM", complete = albums)]
    pub struct Album(String);

    /// play a track
    #[command]
    pub fn play(track: Track, ctx: &Ctx) {
        let _ = (track.0, ctx);
    }

    /// queue an album
    #[command]
    pub fn queue(album: Album, ctx: &Ctx) {
        let _ = (album.0, ctx);
    }

    fn mdma() -> App<Globals, Ctx> {
        app! {
            globals: <Globals as Arg>::parser(),
            commands: [play, queue],
        }
    }

    #[test]
    fn a_spelled_completer_reads_the_node_given_before_it() {
        assert_eq!(
            mdma().complete(cli! { --node a play "" }),
            ["alpha", "anthem"]
        );
        assert_eq!(mdma().complete(cli! { --node b play "" }), ["blues"]);
        assert_eq!(mdma().complete(cli! { play "" }), ["none"]);
        // The completer still filters by the word.
        assert_eq!(mdma().complete(cli! { --node a play an }), ["anthem"]);
    }

    #[test]
    fn a_completer_reads_the_whole_composed_globals() {
        assert_eq!(mdma().complete(cli! { --node a queue "" }), ["a-side"]);
        assert_eq!(mdma().complete(cli! { --node z queue "" }), ["other"]);
        // `Globals` parsed, with no node in it: `Some`, not `None`.
        assert_eq!(mdma().complete(cli! { queue "" }), ["no-node"]);
    }

    /// Required globals: they fail without `--node`.
    #[derive(Debug, Clone, Arg)]
    pub struct Required {
        node: Node,
    }

    /// The take for required globals: `unparsed` when they failed.
    fn takes(_: &str, g: Option<&Required>) -> Vec<(String, Option<String>)> {
        let take = g.map_or("unparsed", |g| g.node.0.as_str());
        vec![(take.to_string(), None)]
    }

    /// A take
    #[derive(Debug, Arg)]
    #[arg(positional = "TAKE", complete = takes)]
    pub struct Take(String);

    /// record a take
    #[command]
    pub fn record(take: Take, ctx: &Ctx) {
        let _ = (take.0, ctx);
    }

    #[test]
    fn a_composite_whose_required_field_failed_is_none() {
        let app = || -> App<Required, Ctx> {
            app! { globals: <Required as Arg>::parser(), commands: [record] }
        };
        assert_eq!(app().complete(cli! { --node a record "" }), ["a"]);
        assert_eq!(app().complete(cli! { record "" }), ["unparsed"]);
    }

    /// tag a track on a node
    ///
    /// # Arguments
    ///
    /// * `node` - The node to tag the track on
    #[command]
    pub fn tag(node: Node, track: Track, ctx: &Ctx) {
        let _ = (node.0, track.0, ctx);
    }

    #[test]
    fn a_parameter_with_an_arguments_override_still_records() {
        let app = || -> App<(), Ctx> {
            app! { globals: pure(()), commands: [tag] }
        };
        assert_eq!(
            app().complete(cli! { tag --node a "" }),
            ["alpha", "anthem"]
        );
        // `--node` is required and missing, so bpaf offers it beside the
        // completer's answer for no node.
        assert_eq!(app().complete(cli! { tag "" }), ["--node", "none"]);
    }

    /// A token: not `Clone`, so it is never recorded — and still derives.
    #[derive(Debug, Arg)]
    #[arg(long = "token", metavar = "TOKEN")]
    pub struct Token(String);

    /// Composed of a type that is not `Clone`: not `Clone` itself.
    #[derive(Debug, Arg)]
    pub struct Secrets {
        token: Option<Token>,
    }

    #[test]
    fn a_type_that_is_not_clone_parses_and_records_nothing() {
        let app = || -> App<Secrets, Ctx> {
            app! { globals: <Secrets as Arg>::parser(), commands: [play] }
        };
        let (secrets, _) = app().parse(cli! { --token t play x }).expect("parses");
        assert_eq!(secrets.token.map(|t| t.0).as_deref(), Some("t"));
        assert_eq!(app().complete(cli! { --token t play "" }), ["none"]);
    }

    /// The node this parse recorded, before and after running a whole other
    /// App's completion from inside this completer.
    fn through_another(_: &str, node: Option<&Node>) -> Vec<(String, Option<String>)> {
        let before = node.map_or("none".to_string(), |n| n.0.clone());
        let inner = mdma().complete(cli! { --node b play "" }).join("+");
        let after = hicli::earlier(|n: Option<&Node>| n.map_or("none".into(), |n| n.0.clone()));
        vec![(format!("{before}/{inner}/{after}"), None)]
    }

    /// A word completed by a completer that parses
    #[derive(Debug, Arg)]
    #[arg(positional = "WORD", complete = through_another)]
    pub struct Nested(String);

    /// complete through another app
    #[command]
    pub fn relay(word: Nested, ctx: &Ctx) {
        let _ = (word.0, ctx);
    }

    #[test]
    fn a_completer_may_parse_and_each_parse_sees_its_own_values() {
        let app = || -> App<Globals, Ctx> {
            app! { globals: <Globals as Arg>::parser(), commands: [relay] }
        };
        // The inner App saw its own `b`; the outer value survived it.
        assert_eq!(app().complete(cli! { --node a relay "" }), ["a/blues/a"]);
    }

    /// The tree mounted as a command of another App: one parse, so its
    /// completers see the outer `--node`.
    #[test]
    fn an_app_mounted_in_another_sees_the_outer_globals() {
        let outer = || -> App<Globals, Ctx> {
            let inner = App::<(), Ctx>::new(pure(()))
                .commands(hicli::commands![play])
                .into_parser();
            App::new(<Globals as Arg>::parser()).command(hicli::command(
                "inner",
                "an inner app",
                inner.command("run"),
                |_, _: &Ctx| {},
            ))
        };
        assert_eq!(
            outer().complete(cli! { --node a inner run play "" }),
            ["alpha", "anthem"]
        );
        assert_eq!(outer().complete(cli! { inner run play "" }), ["none"]);
    }

    /// A colour: a one-argument completer of `&'static str`s.
    fn colours(word: &str) -> Vec<(&'static str, Option<&'static str>)> {
        ["red", "rose"]
            .into_iter()
            .filter(|c| c.starts_with(word))
            .map(|c| (c, Some("a colour")))
            .collect()
    }

    /// A colour
    #[derive(Debug, Arg)]
    #[arg(positional = "COLOUR", complete = colours)]
    pub struct Colour(String);

    /// paint
    #[command]
    pub fn paint(colour: Colour, ctx: &Ctx) {
        let _ = (colour.0, ctx);
    }

    #[test]
    fn a_word_completer_of_static_strs_still_works() {
        let app = || -> App<(), Ctx> {
            app! { globals: pure(()), commands: [paint] }
        };
        assert_eq!(app().complete(cli! { paint r }), ["red", "rose"]);
    }

    // --- the depth returns to 0, whatever ends the parse ---------------------
    //
    // Observed through behaviour: a raw parse at depth 0 starts empty, so a
    // `Node` recorded just before it is gone once it has run.

    /// Record a `Node` outside any App, then run `raw` — a top-level parse
    /// that must start empty — and say whether the `Node` is gone.
    fn starts_empty(raw: impl FnOnce()) -> bool {
        <Node as Arg>::parser()
            .to_options()
            .run_inner(&["--node", "a"][..])
            .expect("parses");
        assert!(hicli::earlier(|n: Option<&Node>| n.is_some()), "recorded");
        raw();
        hicli::earlier(|n: Option<&Node>| n.is_none())
    }

    /// A raw parse of the tree, at the top level.
    fn raw_play() {
        let parser = App::<(), Ctx>::new(pure(()))
            .commands(hicli::commands![play])
            .into_parser();
        parser.run_inner(&["play", "x"][..]).expect("parses");
    }

    /// A completer that panics.
    fn boom(_: &str, _: Option<&Node>) -> Vec<(String, Option<String>)> {
        panic!("a completer that panics")
    }

    /// A word whose completer panics
    #[derive(Debug, Arg)]
    #[arg(positional = "FUSE", complete = boom)]
    pub struct Fuse(String);

    /// light a fuse
    #[command]
    pub fn light(fuse: Fuse, ctx: &Ctx) {
        let _ = (fuse.0, ctx);
    }

    #[test]
    fn a_completer_that_panics_under_complete_leaves_nothing_behind() {
        let app = || -> App<Globals, Ctx> {
            app! { globals: <Globals as Arg>::parser(), commands: [light] }
        };
        let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            app().complete(cli! { --node a light "" })
        }));
        assert!(panicked.is_err(), "the completer panicked");
        // Nothing of the panicked parse is left, and the depth is back at 0.
        assert!(hicli::earlier(|n: Option<&Node>| n.is_none()));
        assert!(starts_empty(raw_play));
    }

    #[test]
    fn a_raw_parse_that_fails_or_shows_help_returns_to_depth_0() {
        let tree = || {
            App::<(), Ctx>::new(pure(()))
                .commands(hicli::commands![play])
                .into_parser()
        };
        assert!(tree().run_inner(&["nope"][..]).is_err(), "unknown");
        assert!(starts_empty(raw_play), "after a failure");
        assert!(tree().run_inner(&["--help"][..]).is_err(), "help");
        assert!(starts_empty(raw_play), "after help");
        assert!(tree().run_inner(&["play", "--help"][..]).is_err(), "help");
        assert!(starts_empty(raw_play), "after a command's help");
    }
}

/// A value whose `Drop` reads what was recorded: replacing it, or forgetting
/// it, must not run that `Drop` while the record is borrowed.
#[derive(Clone)]
pub struct Noisy(String);

impl Drop for Noisy {
    fn drop(&mut self) {
        let _ = earlier(|n: Option<&Noisy>| n.map(|n| n.0.len()));
    }
}

impl Arg for Noisy {
    fn parser() -> impl Parser<Self> {
        remember(positional::<String>("N").map(Noisy))
    }
}

/// take two noisy values
#[command]
pub fn pair(a: Noisy, b: Noisy, ctx: &Ctx) {
    let _ = (&a.0, &b.0, ctx);
}

#[test]
fn a_recorded_values_drop_may_read_what_was_recorded() {
    let app = || -> App<(), Ctx> {
        app! { globals: pure(()), commands: [pair] }
    };
    // The second `Noisy` replaces the first; the parse's end forgets both.
    app().parse(cli! { pair x y }).expect("parses");
    assert!(earlier(|n: Option<&Noisy>| n.is_none()));
}

/// After an `Id`: reads it, and bpaf-mode types record nothing.
fn after_id(_: &str, id: Option<&Id>) -> Vec<Candidate> {
    vec![(id.map_or("none".into(), |i| i.0.clone()), None)]
}

/// A word after an id
#[derive(Debug, Arg)]
#[arg(positional = "NOTE", complete = after_id)]
pub struct Note(String);

/// note on a person
#[command]
pub fn annotate(id: Id, note: Note, ctx: &Ctx) {
    let _ = (id, note.0, ctx);
}

#[test]
fn a_bpaf_mode_type_records_nothing() {
    let app = || -> App<(), Ctx> {
        app! { globals: pure(()), commands: [annotate] }
    };
    assert_eq!(app().complete(cli! { annotate alice "" }), ["none"]);
}
