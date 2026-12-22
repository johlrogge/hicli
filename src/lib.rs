//! `hicli` — CLI-enable your code. A modular, publishable subcommand framework
//! built on [`bpaf`].
//!
//! **New to hicli, or an agent? Start with the [quick reference](quick_reference):**
//! one page, one pattern per section, every snippet compiled.
//!
//! One subcommand = one documented **function**, and one group of subcommands =
//! one documented **module**. [`#[command]`](macro@command) emits the annotated
//! function exactly as written — same name, same signature, same visibility —
//! and *adds* a hidden registration handle beside it;
//! [`#[group]`](macro@group) does the same for a module and **discovers** its
//! children, which are every marked item in the body, in source order. A child
//! is a child because it is in the module, so there is no list to keep in step
//! with the code and no central dispatch `match` anywhere. The result is a tree
//! of [`Command`]s composed by value. Parsing one yields an [`Invocation`]: the
//! selected command with its arguments already bound, which a test can inspect
//! and the run path can run.
//!
//! `hicli` adds four things a `bpaf` CLI usually hand-rolls:
//!
//! - **A tree that is a declaration.** [`#[command]`](macro@command) on a
//!   function, and [`#[group]`](macro@group) on a module, inline or a file.
//!   Each writes a hidden `__hicli_<ident>` handle beside the item, which [`commands!`](macro@commands) and [`app!`] mount by **bare
//!   name** — a group and a command are indistinguishable in a list, which is
//!   the point. Every one of them expands to public API ([`command`](fn@command),
//!   [`group`](fn@group), [`App::new`], [`App::commands`]), so anything that
//!   outgrows a macro can be written out by hand.
//! - **Exit-code remap.** `bpaf` uses `1` for usage errors and `0` for
//!   help/version; [`App::run`] remaps usage to `2` (see [`Stop::exit_code`]).
//!   A command reports its own outcome as a value: a [`Success`] carrying an
//!   exit code and printing nothing (how an external subcommand forwards its
//!   child's code), or a [`Failure`] — usage `2`, runtime `1` — whose message
//!   goes to stderr. Any error converts into a runtime `Failure`, so a command
//!   may return `io::Result<()>`, `anyhow::Result<()>` or
//!   `color_eyre::Result<()>` as written and use `?` freely; the message is the
//!   error's chain, `outer: mid: root`. `hicli` never calls `std::process::exit`: [`App::run`]
//!   *returns* a `std::process::ExitCode`, so destructors run and the consumer's
//!   `main` stays in control.
//! - **First-class in-process testing.** [`App::parse`] / [`App::into_parser`]
//!   drive the whole app with no process side effects, and
//!   [`App::run_with_args`] drives the whole run path — parse, remap, `mk_ctx`,
//!   the command, exit code — returning the code instead of touching the
//!   process, so `App::run` itself is covered by ordinary tests;
//!   [`App::run_captured`] returns what that run printed, as a [`Captured`]. The [`cli!`] /
//!   [`cli_test!`] macros let tests read like the terminal.
//! - **Errors that answer themselves.** A usage error is a [`UsageError`]
//!   (ADR-021): `bpaf`'s message, then — on a line of its own, when `bpaf`
//!   suggested nothing — hicli's `did you mean`, then a blank line and the
//!   usage line of the command the parse reached. The suggestion is an
//!   edit-distance pass (one edit under six letters, two from six; a swapped
//!   pair counts as one) over the listed (non-hidden) names where the word
//!   was typed: the top-level commands, or a plain group's children. Aliases
//!   and hidden names are recognised as exact matches but never suggested, so
//!   a hint never reveals what `--help` does not show. [`App::parse`] returns
//!   the same error [`App::run`] prints, each part a value of its own
//!   ([`Stop`]).
//!
//! `hicli` re-exports [`bpaf`] for its builder API (`hicli::bpaf::positional`
//! and friends). An argument type spelled by [`#[derive(Arg)]`](derive@Arg)'s
//! `#[arg(positional|long|short …)]` expands to `::hicli::bpaf::…` paths only,
//! so a crate whose argument types are all spelled that way needs no `bpaf`
//! dependency of its own. A crate that uses `#[derive(Bpaf)]` — for a `Globals`
//! struct, or an argument type with several fields — also depends on `bpaf`
//! directly: that derive expands to `::bpaf::…` paths that do not resolve
//! through a re-export. `hicli` states the version it needs, and cargo unifies
//! the two into one.
//!
//! # One word, four things
//!
//! Four items share the root word `command`, in three namespaces, and they do
//! not collide:
//!
//! | Spelling | Namespace | What it is |
//! |---|---|---|
//! | [`Command<Ctx>`](Command) | type | one node of the command tree |
//! | [`hicli::command`](fn@command) | value | the function that builds a leaf |
//! | [`#[command]`](macro@command) | macro | the attribute on a function |
//! | [`commands!`](macro@commands) | macro | the registration list |
//!
//! This is the rule [`#[group]`](macro@group) and [`group`](fn@group) already
//! rely on, and it is an ergonomic win, not an accident: **one
//! `use hicli::command;` imports both the attribute and the function**, so a
//! file that declares commands with the attribute and hand-builds one with the
//! function needs no second import and no renaming.
//!
//! # Example
//! ```
//! use hicli::bpaf::{positional, pure, Parser};
//! use hicli::{app, cli, command, group, App, Arg, Outcome};
//!
//! /// The shared context — built once, handed to every command.
//! struct Ctx {
//!     home: String,
//! }
//!
//! /// An argument type. A consumer normally derives it —
//! /// `#[derive(Arg)] #[arg(positional = "TITLE")]` — and this example writes
//! /// the impl by hand to show that an `Arg` is one constructor.
//! struct Title(String);
//!
//! impl Arg for Title {
//!     fn parser() -> impl Parser<Self> {
//!         positional::<String>("TITLE").map(Title)
//!     }
//! }
//!
//! /// events and instances
//! #[group] // a group is an annotated module …
//! mod event {
//!     use super::*;
//!
//!     /// create an event
//!     #[command] // … and a command is an annotated function, left as written
//!     pub fn create(t: Title, ctx: &Ctx) -> Outcome {
//!         println!("[{}] created {}", ctx.home, t.0);
//!         Ok(())
//!     }
//! }
//!
//! fn main() {
//!     // `event` is a name, not a call: `commands!` reads it as the hidden
//!     // handle `#[group]` wrote beside the module.
//!     let a: App<(), Ctx> = app! { globals: pure(()), commands: [event] };
//!
//!     let (_globals, invocation) = a.parse(cli! { event create "My Event" }).unwrap();
//!     assert_eq!(invocation.name(), "create");
//!     // `path()` says *which* `create` — `event create`, not some other group's.
//!     assert_eq!(invocation.path(), ["event", "create"]);
//!
//!     // … and `create` is still the function you wrote, callable by its own
//!     // name, with its own signature, by its tests and its neighbours.
//!     event::create(Title("My Event".into()), &Ctx { home: ".".into() }).expect("ok");
//! }
//! ```
//!
//! A group whose body is a **file** is the same attribute on a `mod`
//! declaration — one file per group, its children discovered by reading it:
//!
//! ```ignore
//! /// events and instances
//! #[group]
//! pub mod event;
//! ```
//!
//! # Curried commands and a group's default command
//!
//! Two shapes a command tree needs beyond leaves and groups (ADR-011):
//!
//! - **A group that parses a value after its name** and hands it to its
//!   commands — `mdma source bandcamp sync`, where `bandcamp` is parsed once by
//!   `source` and `sync` receives it. Declared as `#[group(args = T)]`; the
//!   commands that receive the value are `#[command(curried)]`.
//! - **A group's default command** — `mdma search jazz` beside
//!   `mdma search fact-values-for genre`: the command that runs when no
//!   sibling is named. Declared as `#[command(default)]`.
//!
//! ```ignore
//! /// manage sources
//! #[group(args = SourceName)]
//! pub mod source {
//!     use super::*;
//!
//!     /// list sources — a *fixed* sibling: takes no source name
//!     #[command]
//!     pub fn list(ctx: &Ctx) -> Outcome { /* … */ }
//!
//!     /// sync a source — receives the group's `SourceName` as its first
//!     /// owned parameter
//!     #[command(curried)]
//!     pub fn sync(name: SourceName, apply: Apply, ctx: &Ctx) -> Outcome { /* … */ }
//!
//!     /// jobs of a source — a group *inside* the curried slot: every child
//!     /// is curried over the same `SourceName`
//!     #[group(curried = SourceName)]
//!     pub mod job {
//!         use super::*;
//!
//!         /// cancel a job
//!         #[command(curried)]
//!         pub fn cancel(name: SourceName, id: JobId, ctx: &Ctx) -> Outcome { /* … */ }
//!     }
//! }
//!
//! /// search the library
//! #[group]
//! pub mod search {
//!     use super::*;
//!
//!     /// list values for a fact type
//!     #[command]
//!     pub fn fact_values_for(t: FactType, ctx: &Ctx) -> Outcome { /* … */ }
//!
//!     /// search by text
//!     #[command(default)]
//!     pub fn query(f: Filters, q: Query, ctx: &Ctx) -> Outcome { /* … */ }
//! }
//! ```
//!
//! **`#[command(curried)]`** curries the function over its **first owned
//! parameter**: that parameter is not parsed by the command, it is handed
//! over by the enclosing group. The function is still the function you wrote —
//! `source::sync(name, apply, &ctx)` is an ordinary call. Its registration is
//! a [`Curried`] node ([`curried_command`]), which can only be mounted in a
//! curried group: handing one to [`App::command`] is a compile error.
//!
//! **`#[group(args = T)]`** parses one `T` (through
//! [`<T as Arg>::parser`](trait@Arg)) right after the group's name. Its
//! `#[command(curried)]` children — and its `#[group(curried = T)]` children
//! — receive it; its unmarked children are **fixed siblings**, which take no
//! value and are **matched first**: a value spelled like a fixed sibling's
//! name or alias is that sibling. The hand-written equivalent is
//! [`group_args`].
//!
//! **`#[group(curried = T)]`** is a group that sits *after* an enclosing
//! value: it parses nothing itself, and every child is curried over the same
//! `T` (`source bandcamp job cancel 7`). It expands to [`group`](fn@group) over
//! [`Curried`] children.
//!
//! **`#[command(default)]`** runs when no sibling is named, and **answers to
//! no word** of its own: `search jazz` runs it with `jazz` as its first
//! positional, and its [`Invocation::path`] is the group's (`["search"]`). A
//! named sibling wins its own word; `search -- fact-values-for` searches for
//! that word. Its arguments are listed in the group's `--help` under its
//! help — its doc comment, one paragraph (see below for a default without
//! any). The usual ordering rule applies with full force: a default's
//! **positionals must come last**, after every option — so a default with a
//! positional is still a command that ends in its positional. Broken, it
//! still parses, but rendering `--help` anywhere in the group panics with
//! bpaf's "positional and command items must be placed in the right most
//! position" — in any build; a debug build catches it early, when the tree is
//! folded. A group holds at most one default; a default cannot be at the top
//! level, cannot live in a curried group, and takes no alias, `hide`, details
//! or footer — all panics when the tree is folded. The hand-written
//! equivalent is [`Node::by_default`].
//!
//! What `--help` and completion show:
//!
//! - `source --help` lists the curried commands under
//!   `Commands for SOURCE-NAME:`, the value itself — its field doc — under
//!   `Available positional items:`, and the fixed siblings under
//!   `Available commands:`; `source bandcamp sync --help` reads
//!   `Usage: source SOURCE-NAME sync …`.
//! - A `T` with no positional — a composed struct of options — is the group's
//!   options (ADR-020): its curried commands are listed under
//!   `Commands taking [--dry-run] [--depth=N]:`, the options are accepted
//!   anywhere after the group's name, and a missing command is reported after
//!   the group (``expected a command after `library`: …``).
//! - A default's help — its one-paragraph doc comment — titles its options in
//!   the group's `--help`. A default without options has none to title, so its
//!   help is shown under
//!   `Usage:` instead, and the usage reads `archive [COMMAND ...]`: naming a
//!   command is optional.
//! - Completing a non-empty word where the value — or the default's first
//!   positional — goes offers the sibling commands whose names start with it,
//!   beside the value's own candidates (`source l` → `list`).
//! - A value with no curried command after it lists the curried commands
//!   (``expected a command after `bandcamp`: `sync` or `status` ``), and a typo
//!   of one gets a `did you mean` (`source bandcamp snyc`).
//!
//! Known limits: `source <TAB>`, with nothing typed, also offers the curried
//! commands, which are not valid until a value is typed; when the value's
//! completer has exactly one match for a typed word, a fixed sibling that
//! also starts with it is not offered; `source bandcamp --help` shows the
//! group's page; a typo of a
//! named sibling in front of a default is silently the default's value.
//!
//! # Features
//!
//! - **`color`** (on by default) — [`App::run`] prints help and errors in
//!   colour on a terminal: section headings bold and underlined, option names
//!   bold, metavariables underlined, and the `Error: ` prefix on a usage error
//!   or a [`Failure`] bold red (ADR-015). It turns on `bpaf`'s `color` feature;
//!   hicli has no code of its own behind it.
//!
//! Colour is decided every time something is printed, by `bpaf` through the
//! [`supports-color`](https://docs.rs/supports-color) crate, and needs **both**
//! stdout and stderr to qualify — so `app --help | less` and
//! `app --help 2>/dev/null` both print plain text. For each stream, in order
//! (verified against `supports-color` 3.0):
//!
//! 1. `FORCE_COLOR` set to anything but `0` or `false` (an empty value
//!    included) forces colour on — even into a pipe, and over `NO_COLOR`.
//!    Only when `FORCE_COLOR` is unset, `CLICOLOR_FORCE` set to anything but
//!    `0` does the same.
//! 2. Otherwise `NO_COLOR` set to anything but `0` — **an empty value
//!    included** — turns colour off, as do `TERM=dumb` and a stream that is not
//!    a terminal (unless `IGNORE_IS_TERMINAL` is set to anything but `0`).
//! 3. Otherwise there is colour if anything says the terminal has some:
//!    `TERM` set (and not `dumb`; on Windows, unset too), `COLORTERM` set, `CLICOLOR` set to anything
//!    but `0`, or a CI environment. `CLICOLOR=0` alone is therefore not an off
//!    switch; `NO_COLOR=1` is.
//!
//! The environment is the only control: there is no `--color=WHEN` flag,
//! because `bpaf` keeps its colour choice private.
//!
//! To print plain text always, turn the feature off:
//! `hicli = { version = "0.5", default-features = false }`. Bright colours
//! instead of the dull default come from `bpaf` itself: add
//! `bpaf = { version = "0.9", features = ["bright-color"] }` beside `hicli`.
//!
//! The test seams never colour: [`App::parse`] and [`App::complete`] return
//! plain text, without the `Error: ` prefix, whatever the feature and the
//! environment — so a snapshot test is the same everywhere.

pub use bpaf;

/// Register one documented function as a [`Command`] — and leave the function
/// exactly as it is.
///
/// ```
/// use hicli::bpaf::{positional, pure, Parser};
/// use hicli::{cli, command, App, Arg, Outcome};
///
/// /// The shared context — built once, handed to every command.
/// struct Ctx { home: String }
///
/// /// An argument type. A consumer normally derives it —
/// /// `#[derive(Arg)] #[arg(positional = "TITLE")]` — and this example writes
/// /// the impl by hand.
/// struct Title(String);
///
/// impl Arg for Title {
///     fn parser() -> impl Parser<Self> { positional::<String>("TITLE").map(Title) }
/// }
///
/// /// create an event
/// ///
/// /// The event directory is created if it does not exist.
/// #[command]
/// pub fn create(t: Title, ctx: &Ctx) -> Outcome {
///     println!("[{}] created {}", ctx.home, t.0);
///     Ok(())
/// }
///
/// fn main() {
///     // The command is registered by name — no parentheses, no repeated name,
///     // no repeated help.
///     let app: App<(), Ctx> = hicli::app! {
///         globals: pure(()),
///         commands: [create],
///     };
///     let (_globals, invocation) = app.parse(cli! { create "Summer Party" }).expect("parses");
///     assert_eq!(invocation.path(), ["create"]);
///
///     // … and `create` is still the function you wrote: same name, same
///     // arguments, callable by its neighbours and by its tests.
///     create(Title("Summer Party".into()), &Ctx { home: ".".into() }).expect("ok");
/// }
/// ```
///
/// # What it reads
///
/// | From | Becomes |
/// |---|---|
/// | the ident, `_` → `-` (`add_admin` → `add-admin`) | the command's name; override it with `#[command(name = "…")]` |
/// | the doc comment's first paragraph, its lines joined by a space | the `help` **and** the heading of `app <cmd> --help` |
/// | the rest of the doc comment, after the first blank line, up to an `# Arguments` or examples heading | [`Node::details`] — prose, reflowed by `bpaf` |
/// | an `# Arguments` section | per-parameter help overrides; see [below](#overriding-an-arguments-help) |
/// | a trailing `# Examples` / `Examples:` section | [`Node::footer`] — printed verbatim after the options |
/// | `#[command(alias = "…")]`, repeatable | [`Node::alias`] — another spelling; not listed, path stays canonical |
/// | `#[command(hide)]` | [`Node::hide`] — left out of help, completion and suggestions; still parses |
/// | `#[command(curried)]` | the **first owned parameter** is handed over by the enclosing `#[group(args = T)]` instead of parsed; see [Curried commands](crate#curried-commands-and-a-groups-default-command) |
/// | `#[command(default)]` | [`Node::by_default`] — runs when no sibling is named, answers to no word; positionals last |
/// | each **owned** parameter `p: T` | one argument type; its parser is `<T as Arg>::parser()`, composed in declaration order |
/// | an owned parameter `p: Option<T>` | "`T`, if given": `T`'s parser made optional, `T` keeping its own `FromStr`, help and completion. `T` must be required — everything not marked optional ([`Arg::OPTIONAL`]) is, and the derive marks it — or a compile error says `Option<T>` would always be `Some` |
/// | the single `&T` parameter | the context; `T` is the command's `Ctx`. Conventionally last, but first works too |
/// | the return type | anything implementing [`IntoOutcome`]: `()`, [`Success`], or `Result<(), E>` / `Result<Success, E>` with `E: Into<Failure>` — [`Outcome`], `io::Result<()>`, `anyhow::Result<()>`, `color_eyre::Result<()>`, … (ADR-012) |
///
/// A command with **no** `&T` parameter is generic over `Ctx`, so it can be
/// mounted in any app.
///
/// # The doc comment has three slots
///
/// All of a command's help text lives in its doc comment (ADR-008, ADR-016):
/// the first paragraph is the **help** — its lines joined by a space, so a
/// long help may wrap onto a second `///` line — the prose after the first
/// blank line the **details**, and a trailing section headed by a line that is
/// exactly `# Examples` or `Examples:` the **footer**. Put a blank `///` line
/// between the help and the details:
///
/// ````ignore
/// /// search the library
/// ///
/// /// Matches are printed newest first.
/// ///
/// /// # Examples
/// ///
/// /// ```sh
/// /// mdma search --artist Bowie
/// /// mdma search --added=-7 --genre jazz
/// /// ```
/// #[command(alias = "s")]
/// pub fn search(q: Query, ctx: &Ctx) -> Outcome { /* … */ }
/// ````
///
/// renders, at the end of `mdma search --help`, after the options:
///
/// ```text
/// Examples:
///   mdma search --artist Bowie
///   mdma search --added=-7 --genre jazz
/// ```
///
/// The body loses its code fences, its common indentation and its leading and
/// trailing blank lines, and is indented by two; interior blank lines stay.
/// The heading is printed as `Examples:` however it was spelled, and a heading
/// with nothing under it is a compile error. `## Examples` is not the heading.
///
/// **Fence examples as ```` ```sh ````.** In a library crate rustdoc compiles
/// an untagged ```` ``` ```` block, a ```` ```rust ```` block or an indented
/// code block as a doctest — on private items too — and a shell command line
/// is not Rust. Keep each example under 100 columns: `bpaf` wraps longer
/// lines, and the continuation loses its indentation.
///
/// # Overriding an argument's help
///
/// A parameter whose type is spelled by `#[arg(positional|long|short …)]`
/// shows its type's help — the type's doc comment's first paragraph — in
/// every command that takes it. One command can say something else in an
/// `# Arguments` section, between the details and the examples:
///
/// ```ignore
/// /// List tracks
/// ///
/// /// Prints one track per line.
/// ///
/// /// # Arguments
/// ///
/// /// * `by` - Order for this listing
/// #[command]
/// fn list(by: SortOpt, ctx: &Ctx) { /* … */ }
/// ```
///
/// Each entry is `` * `name` - help `` (or `` - `name` - help ``), named after
/// the parameter, and may continue on lines indented past its bullet, which
/// are joined with a space; a blank line, the next bullet or the end of the
/// section ends it. The section is not part of the details. Only the help row
/// changes — usage, completion and errors are the type's — and the handle
/// builds that parameter with [`ArgHelp::parser_with_help`] instead of
/// [`Arg::parser`](trait@Arg). A heading written *after* the examples heading
/// is examples text, printed verbatim.
///
/// Rejected, each pointing at its doc line: a line that is not an entry, a
/// name that is not a parameter, the context, a curried parameter (its group
/// parses it), a name given twice, an empty section, the section on a
/// `#[group]` or on a `#[command(default)]` — and, as E0277, an entry for a
/// type that is not [`ArgHelp`], such as one spelled by `#[derive(Bpaf)]`.
///
/// # Argument order
///
/// The parameters are composed with `bpaf`'s `construct!` in declaration
/// order, so `bpaf`'s rule applies: every argument struct containing a
/// positional must come **after** the ones that do not. Declare switches and
/// options first, positionals last. (It is a rule about the parameter order,
/// not the typed one — a `--flag` is still accepted anywhere on the command
/// line.)
///
/// For types `#[derive(Arg)]` spelled or composed, a broken order is a
/// compile error (ADR-022), pointing at the parameter to move:
///
/// ```text
/// error[E0080]: evaluation panicked: `force: Force` is an option, but it comes
/// after `name: Name`, which takes a positional: bpaf reads a command's options
/// before its positionals, so move `force` before `name`
/// ```
///
/// A hand-written or bpaf-mode type claims nothing, and a debug build catches
/// its order when the app is built (it renders `--help` once).
///
/// A command whose **only** parsed parameter is a composed struct drops the
/// struct's heading, so its rows share "Available options:" with
/// `-h, --help`, which `bpaf` always prints there.
///
/// `#[command]` has no parameter attributes and never sees an argument's
/// spelling: positionals, switches, help, guards and defaults all live in the
/// argument type — spelled by [`#[derive(Arg)]`](derive@Arg)'s
/// `#[arg(positional|long|short …)]`, or by `#[derive(Bpaf)]` (which needs a
/// direct `bpaf = "0.9"` dependency, because that derive expands to
/// `::bpaf::…` paths). The one thing a command may say about an argument is a
/// different help row, in its `# Arguments` section (above).
///
/// # A parameter's type is resolved through [`Arg`](trait@Arg)
///
/// Each owned parameter's parser is `<T as Arg>::parser()` — one trait call,
/// not a name guessed at the call site. Everything about *how* an argument
/// parses is therefore one line on the type, written once and inherited by
/// every command that takes it, including the ones not written yet. The usual
/// spelling is the derive:
///
/// ```ignore
/// /// The event's title
/// #[derive(Debug, Clone, Arg)]
/// #[arg(positional = "TITLE")]
/// pub struct Title(pub String);
///
/// // or, for several arguments together, a struct of argument types:
/// #[derive(Debug, Clone, Arg)]
/// pub struct Filters {
///     pub artist: Artist,
///     /// Only tracks nobody has played yet
///     pub unplayed: Unplayed,
/// }
/// ```
///
/// A **primitive** parameter is a compile error, deliberately: `hicli` ships
/// no `Arg` impls for `String`, `u64`, `PathBuf` or anything else, so
/// `fn create(name: String, ctx: &Ctx)` fails with
/// *"`String` is not a hicli argument type"* pointing at `name: String` and
/// naming the newtype to write. The metavar and the positional-vs-option
/// question are yours, and a blanket impl would have to invent both.
///
/// The snake_case rule that used to live here — `EventRef` → `event_ref()` —
/// is now [`#[derive(Arg)]`](derive@Arg)'s, which in bpaf mode calls the
/// constructor `#[derive(Bpaf)]` writes and in spelled mode writes that
/// constructor itself. A type whose parser outgrows both
/// writes [`Arg::parser`] by hand, and `#[command]` cannot
/// tell the difference.
///
/// # What it writes
///
/// **Your function, untouched** — same name, same signature, same visibility,
/// same attributes in the same order, same body — and one hidden item beside
/// it, the *handle*:
///
/// ```ignore
/// // exactly what you wrote:
/// pub fn create(r: EventRef, t: Title, ctx: &Ctx) -> Outcome { /* your body */ }
///
/// // … and the handle, added:
/// #[doc = "`hicli` registration handle for [`create`]."]
/// #[doc(hidden)]
/// #[allow(unreachable_pub)]
/// pub fn __hicli_create() -> ::hicli::Command<Ctx> {
///     ::hicli::command(
///         "create",
///         "create an event",
///         {
///             let a0 = <EventRef as ::hicli::Arg>::parser();
///             let a1 = <Title as ::hicli::Arg>::parser();
///             ::hicli::bpaf::construct!(a0, a1,)
///         },
///         |(a0, a1), ctx: &Ctx| create(a0, a1, ctx),
///     )
///     .details("The event directory is created if it does not exist.")
/// }
/// ```
///
/// The parsers are bound to locals rather than inlined because `bpaf`'s
/// `construct!` accepts only a single-segment `ident()` call as an element. At
/// arity 0 the parser is `::hicli::bpaf::pure(())`; at every other arity the
/// trailing comma is load-bearing, since `construct!(a0)` yields a parser *of a
/// parser*.
///
/// Both are plain Rust calling this crate's public API, so a command that
/// outgrows the macro can be written out by hand with [`command`](fn@command)
/// and nothing is lost.
///
/// A `#[cfg(…)]` or `#[cfg_attr(…)]` on the function is *copied* onto the
/// handle, so a command that is configured out takes its registration with it.
///
/// # Registration is by handle
///
/// The handle is **always** `pub` — a private command in a private module is
/// still registered from the module that contains it — and its name is a
/// documented convention: `__hicli_` followed by the function's ident,
/// unescaped (`fn r#move` → `__hicli_move`). [`commands!`](macro@commands) is
/// what applies it: a bare path in a list has its last segment rewritten, so
/// `commands![create]` is `__hicli_create()` and
/// `commands![other::cli::event]` is `other::cli::__hicli_event()`.
/// [`app!`] routes its list through the same macro; an enclosing
/// [`#[group]`](macro@group) calls the same handle directly.
///
/// A handle is an ordinary function returning a [`Command`], so
/// `App::command(__hicli_create)` works where one is genuinely wanted — but
/// the bare-name form is the one to write.
///
/// # Naming
///
/// The function keeps its own name, so a command that calls itself recursively
/// calls *itself*, and a command can call its neighbour by name — `create(dir,
/// name, ctx)` is just a function call.
///
/// What still shares the value namespace is the snake_case constructor of an
/// argument type — written by `#[derive(Bpaf)]`, or by
/// [`#[derive(Arg)]`](derive@Arg) in spelled or composed mode: a struct `Create` gets
/// `fn create()`, which collides with `#[command] fn create` with an ordinary
/// *"name defined multiple times"* error. `#[command]` no longer names that
/// constructor — [`#[derive(Arg)]`](derive@Arg) does — but the clash is between
/// two items in one scope, so it is unchanged. Name an argument type after what
/// it *carries*, not after the command that takes it — `EventDir`, `EventName`,
/// or `CreateArgs` when it is genuinely the bag of arguments for `create`.
/// `tests/cli.rs` uses `CreateArgs` for this reason.
///
/// The doc comment on a `#[derive(Bpaf)]` argument type — and on a `Globals`
/// struct — is rendered by `bpaf` as a header in `--help`, so keep it to a
/// single user-facing line and leave developer prose to `//` comments beside
/// it. That is bpaf mode only: on a type spelled by `#[arg(positional|long|short
/// …)]`, the doc comment's first paragraph is the argument's help row, and the
/// rest is rustdoc only.
///
/// # Rejections
///
/// Each of these is a compile error pointing at the token to change:
///
/// - **no doc comment** — a command's help is its documentation, so there is
///   none to fall back on;
/// - **more than one `&T` parameter**, or a `&mut T` — the context is single
///   and shared;
/// - **a `self` receiver**, generics or lifetimes, `async`, `unsafe`, an
///   `extern` ABI;
/// - **an owned parameter that is not a named type** (a tuple, `impl Trait`) —
///   there is no type to ask for an [`Arg`](trait@Arg) impl;
/// - **an owned parameter whose type is not an [`Arg`](trait@Arg)** — a
///   primitive such as `String`, reported by the trait itself with the newtype
///   to write;
/// - **`Option<T>` of a type that succeeds when its argument is absent** — an
///   `Option` or `Vec` inside, a switch, a struct whose fields are all
///   optional — evaluated at compile time (E0080, `` `T` succeeds when its
///   argument is absent, so `Option<T>` would always be `Some` … ``), pointing
///   at `T`; `Option<Option<T>>`; and `Option<…>` as a `curried` command's
///   first parameter, which its group always hands over;
/// - **a pattern parameter** (`Words(w): Words`) — the handle's closure calls
///   the function by naming its arguments; take `w: Words` and use `w.0`;
/// - **an examples heading with nothing under it**;
/// - **any attribute key but `name`, `alias`, `hide`, `curried` and
///   `default`** — help, details, footer and usage all live in the doc
///   comment, never in a key;
/// - **`curried` and `default` together**, or `curried` on a function with no
///   owned parameter to curry;
/// - **`name` or `hide` given twice**;
/// - **an alias that is empty, contains whitespace, starts with `-`, repeats
///   another alias, or equals the command's own name**.
///
/// Two *siblings* answering to the same word — one's name is the other's
/// alias, say — cannot be seen from one function, so that is a panic when the
/// tree is folded ([`App::into_parser`] / `run`), like an empty group.
pub use hicli_macros::command;

/// Register a documented module as a group of commands — and leave the module
/// exactly as it is.
///
/// ```
/// use hicli::bpaf::pure;
/// use hicli::{app, cli, command, group, App, Outcome};
///
/// /// The shared context — built once, handed to every command.
/// struct Ctx;
///
/// /// events and instances
/// ///
/// /// An event is a directory; an instance is a branch of it.
/// #[group]
/// pub mod event {
///     use super::*;
///
///     /// create an event
///     #[command]
///     pub fn create(ctx: &Ctx) -> Outcome {
///         let _ = ctx;
///         Ok(())
///     }
///
///     /// manage audiences
///     #[group]
///     pub mod audience {
///         use super::*;
///
///         /// define an audience
///         #[command]
///         pub fn define(ctx: &Ctx) -> Outcome {
///             let _ = ctx;
///             Ok(())
///         }
///     }
/// }
///
/// fn main() {
///     // `event` is registered by name, like a command: a group and a command
///     // are the same thing in a list.
///     let a: App<(), Ctx> = app! { globals: pure(()), commands: [event] };
///     let (_globals, invocation) = a.parse(cli! { event audience define }).expect("parses");
///     assert_eq!(invocation.path(), ["event", "audience", "define"]);
/// }
/// ```
///
/// # What it reads
///
/// | From | Becomes |
/// |---|---|
/// | the ident, `_` → `-` (`add_admin` → `add-admin`) | the group's name. There is no `name = "…"` override |
/// | the doc comment's first paragraph, its lines joined by a space | the `help` **and** the heading of `app <group> --help` |
/// | the rest of the doc comment, after the first blank line, up to an examples heading | [`Node::details`] |
/// | a trailing `# Examples` / `Examples:` section | [`Node::footer`], exactly as for [`#[command]`](macro@command) |
/// | `#[group(alias = "…")]`, repeatable | [`Node::alias`] — another spelling of the group |
/// | `#[group(hide)]` | [`Node::hide`] — left out of its parent's help, completion and suggestions; still parses |
/// | `#[group(args = T)]` | parse one `T` after the group's name and hand it to the `#[command(curried)]` children; unmarked children are fixed siblings, matched first ([`group_args`]) |
/// | `#[group(curried = T)]` | a group after an enclosing value: every child is curried over the same `T` |
/// | every marked item in the body, **in source order** | the group's children |
/// | the first `&T` among the children | the group's `Ctx` (see below) |
///
/// **A child is a child because it is in the module.** A `fn` carrying
/// `#[command]` and a `mod` carrying `#[group]` are children; everything else —
/// argument structs, `impl` blocks, an ordinary `mod`, `#[cfg(test)] mod tests`
/// — is not. There is no list to keep in step with the code, so a command that
/// was written can never be a command that was never registered, and moving a
/// command in `--help` means moving a function.
///
/// A child's `#[cfg(…)]` / `#[cfg_attr(…)]` rides on its *registration*, so a
/// command that is configured out is not advertised either; the module's own
/// `#[cfg]` does the same for the whole group.
///
/// # The context type
///
/// A group's handle has to name the `Ctx` of the [`Command`] it returns, and a
/// `fn` cannot infer its return type. In order:
///
/// 1. `#[group(ctx = T)]`, when you say so (beside `alias` and `hide`, the
///    attribute's only other keys);
/// 2. otherwise the **first** `&T` in a depth-first, source-order walk of the
///    children: a group's context is whatever its commands already take;
/// 3. otherwise the handle is **generic over `Ctx`**, exactly as a context-free
///    `#[command]`'s is, so a context-free group mounts in any app.
///
/// A lifted type has to mean the same thing one module up, where the handle is
/// written: a single ident (`Ctx`), a `crate::…` path or a leading-`::` path.
/// A module-relative one (`super::Ctx`) is a compile error naming
/// `#[group(ctx = …)]`. Two children naming two *different* context types is
/// not diagnosed — `Ctx` and `crate::Ctx` are the same type spelled two ways —
/// so the first wins and the second is an ordinary type mismatch at its own
/// registration.
///
/// # What it writes
///
/// **Your module, untouched** — including the `#[command]` and `#[group]`
/// attributes inside it, which rustc expands next — and one hidden item beside
/// it in the *parent* scope, the *handle*:
///
/// ```ignore
/// #[doc = "`hicli` registration handle for [`event`]."]
/// #[doc(hidden)]
/// #[allow(unreachable_pub)]
/// pub fn __hicli_event() -> ::hicli::Command<Ctx> {
///     #[allow(unused_mut)]
///     let mut __children: ::std::vec::Vec<::hicli::Command<Ctx>> = ::std::vec::Vec::new();
///     __children.push(event::__hicli_create());
///     __children.push(event::__hicli_audience());
///     ::hicli::group("event", "events and instances", __children)
///         .details("An event is a directory; an instance is a branch of it.")
/// }
/// ```
///
/// It is plain Rust calling this crate's public API, so a group that outgrows
/// the macro can be written out by hand with [`group`](fn@group) and nothing is
/// lost. The handle reaches exactly **one level down**, which is why every
/// handle can be `pub` without leaking anything: `pub` inside a private module
/// is still private.
///
/// # One name, two things
///
/// `#[group]` the attribute and [`group`](fn@group) the function share the name
/// `group` in two different namespaces — the macro namespace and the value
/// namespace — and do not collide. **One `use hicli::group;` imports both**,
/// so a file that declares groups with the attribute and hand-builds one with
/// the function needs no second import and no renaming. The same is true of
/// [`#[command]`](macro@command) and [`command`](fn@command).
///
/// # Registering something the macro cannot express
///
/// An external subcommand, or any hand-built [`Command`], cannot be a
/// discovered child — there is no item to mark. Write the group's handle
/// yourself, by the documented convention, and `commands![tools]` finds it:
///
/// ```
/// # use hicli::bpaf::pure;
/// # use hicli::{cli, commands, App, Command, ExternalCommand};
/// # struct Ctx;
/// /// print the version
/// #[hicli::command]
/// fn version() {}
///
/// /// `hicli` registration handle for the hand-built `tools` group.
/// #[doc(hidden)]
/// pub fn __hicli_tools() -> Command<Ctx> {
///     hicli::group(
///         "tools",
///         "the odds and ends",
///         commands![
///             version,
///             hicli::external(ExternalCommand::new("fmt", "format things", "/opt/bin/fmt")),
///         ],
///     )
/// }
///
/// fn main() {
///     let a: App<(), Ctx> = hicli::app! { globals: pure(()), commands: [tools] };
///     let (_globals, invocation) = a.parse(cli! { tools fmt }).expect("parses");
///     assert_eq!(invocation.path(), ["tools", "fmt"]);
/// }
/// ```
///
/// # Rejections
///
/// Each of these is a compile error pointing at the token to change:
///
/// - **no doc comment, or a blank one** — a group's help is its documentation
///   (ADR-001). This was a runtime panic before the attribute could read the
///   text;
/// - **an empty group** — a group with no commands cannot be mounted, so it is
///   refused where it is written. ([`group`](fn@group) still panics at fold
///   time for a hand-built one);
/// - **`#[group]` on anything but a module**;
/// - **any argument but `ctx = <Type>`, `args = <Type>`, `curried = <Type>`,
///   `alias = "…"` and `hide`**, and `ctx` or `hide` given twice; `args` and
///   `curried` together;
/// - **a bad alias** — by [`#[command]`](macro@command)'s rules, including one
///   equal to the group's own name;
/// - **an examples heading with nothing under it**;
/// - **a module-relative context type** among the children;
/// - **a file group inside an inline group** (`#[group] mod b;` in the body of
///   an inline `#[group] mod a { … }`, with no `#[path]`) — it would resolve
///   against the wrong directory (see [File modules](#file-modules)); make `b`
///   inline, or move `a` to its own file.
///
/// A file module adds the rejections listed under
/// [File modules](#file-modules).
///
/// # File modules
///
/// The same attribute on a `mod` **declaration** makes a group whose body is
/// another file:
///
/// ```ignore
/// use hicli::group;
///
/// /// events and instances
/// ///
/// /// An event is a directory; an instance is a branch of it.
/// #[group]
/// pub mod event;
///
/// /// identity
/// #[group(ctx = Ctx)]
/// pub mod id;
/// ```
///
/// Everything above reads the same way — the name from the ident, the help from
/// the doc comment, the children from the module's items in source order, the
/// context from the first `&T` among them — with one difference: the items are
/// in another file, which the macro **reads** and parses. `examples/files/` in
/// the repository is a working CLI written this way. (The example above is
/// `ignore`d because a doctest's source is a synthetic file with no module tree
/// beside it.)
///
/// ```text
/// <doc comment>
/// [#[cfg(…)]] [#[path = "…"]]
/// #[group(ctx = T, alias = "…", hide)]   // every key optional
/// <visibility> mod <ident> ;
/// ```
///
/// The keys are written on the attribute exactly as for an inline module. A
/// `#[cfg]` on the declaration rides onto the group's registration as it does
/// for an inline one — and a configured-out declaration needs no file at all.
/// An author's `#[path]` is honoured and re-emitted untouched; write it before
/// `#[group]`.
///
/// ## Finding the file
///
/// The Reference's rules, applied to the file the declaration is in:
///
/// - an explicit `#[path = "…"]` **wins**, and is relative to the declaring
///   file's directory;
/// - a **mod-rs** file (`mod.rs`, `lib.rs`, `main.rs`, or a crate root such as
///   `examples/demo.rs`) searches its own directory — `src/lib.rs` finds
///   `src/event.rs` or `src/event/mod.rs`;
/// - a **non-mod-rs** file `x.rs` searches `x/` — `src/event.rs` finds
///   `src/event/audience.rs` or `src/event/audience/mod.rs`.
///
/// rustc must read exactly the bytes the macro read, so the macro **emits
/// `#[path = "<relative>"]` only when rustc's own rules would not find the
/// file**: under a crate root not named `lib.rs`/`main.rs` that keeps its
/// modules in a same-named directory (`tests/cli.rs` + `tests/cli/`), for a
/// group nested in a file that was itself loaded through `#[path]`, or when
/// both `x.rs` and `x/mod.rs` exist. That settles the one question a proc
/// macro cannot ask the compiler — *is this declaring file a crate root?* —
/// wherever it would matter. Otherwise the declaration goes out as written, so
/// plain `mod helper;` items inside a group file resolve as in any Rust file:
/// `src/source.rs`'s `mod helper;` is `src/source/helper.rs`. An emitted path
/// is always relative to the declaring file's directory; an absolute path
/// never appears in the output.
///
/// Inside a file loaded through `#[path]` — an author's own or an emitted one
/// — rustc treats the file as mod-rs and resolves plain submodules **beside**
/// it, not in a directory named after it; give those submodules their own
/// `#[path]`.
///
/// ## Rebuilds
///
/// Nothing to do: the file is `mod`-linked into the crate, so it is in cargo's
/// dep-info and editing it re-runs the macro like any other source change.
///
/// ## It must be at a file's top level
///
/// Rust resolves `mod x;` inside an inline `mod a { … }` against `a/`, and a
/// proc macro cannot see the inline module path it sits in. Inside an inline
/// `#[group]` that is refused where it is written; inside a plain inline `mod`
/// it fails with *"cannot find the file for module"*, whose note says so.
/// Inside an inline module, write [`#[group]`](macro@group) on an inline module
/// instead.
///
/// ## Rejections only a file module has
///
/// - **the file was not found** — the message lists every candidate it tried,
///   and notes the top-level-only rule above;
/// - **the file is not valid Rust**, or could not be read — the message names
///   the file and quotes the compiler's or the operating system's reason;
/// - **the source file cannot be located** (`--remap-path-prefix`, or a front
///   end that discloses no path) — there is nothing to read, so the message
///   points at the inline form.
pub use hicli_macros::group;

/// Build a `Vec<Command<Ctx>>` from a list of registrations.
///
/// **A bare path always names a handle.** `create` is the handle `#[command] fn
/// create` wrote (`__hicli_create()`), `audience` is the one
/// [`#[group]`](macro@group) wrote beside `mod audience`, and
/// `audience::define` is either of them one module along — the last
/// segment is rewritten, the rest of the path is kept as written. Anything that
/// is *not* a bare path is an expression, and goes through
/// [`IntoCommand::into_command`]; a trailing comma is accepted, and an empty
/// list yields an empty `Vec` (which a group still refuses at fold time).
///
/// ```
/// # use hicli::{commands, Command, ExternalCommand};
/// # struct Ctx;
/// /// apply everything
/// #[hicli::command]
/// fn apply(ctx: &Ctx) {
///     let _ = ctx;
/// }
///
/// fn main() {
///     let cs: Vec<Command<Ctx>> = commands![
///         apply,
///         hicli::external(ExternalCommand::new("foo", "an external", "/opt/bin/foo")),
///     ];
///     assert_eq!(cs.iter().map(Command::name).collect::<Vec<_>>(), ["apply", "foo"]);
/// }
/// ```
///
/// # A local is not a name
///
/// Because a bare path is a name, a local variable that already holds a
/// [`Command`] cannot be written bare — `commands![c]` looks for a handle
/// called `__hicli_c`. Write it as an expression — `(c)` — or skip the macro
/// and hand the `Vec` over yourself, `App::commands(vec![c])`:
///
/// ```
/// # use hicli::{commands, App, Command};
/// # use hicli::bpaf::pure;
/// # struct Ctx;
/// let c: Command<Ctx> = hicli::command("apply", "apply everything", pure(()), |(), _: &Ctx| {});
/// let cs: Vec<Command<Ctx>> = commands![(c)];          // parenthesised: an expression
/// let _app: App<(), Ctx> = App::new(pure(())).commands(cs);
/// ```
///
/// # Forwarding
///
/// A macro of your own that wraps `commands!` should forward its list as
/// **token trees** (`$($c:tt)*`), not as `$c:expr`: an `:expr` capture wraps
/// each element in an invisible group, which says "expression" about something
/// whose whole meaning here is that it is a *name*. `commands!` peels those
/// groups, so the other form works too — but forwarding token trees is what
/// keeps the list literally the list the user wrote. [`app!`] does it that way.
pub use hicli_macros::commands;

/// Build an argv `Vec<String>` from **raw command-line tokens** — no wrapping
/// string literal — so the call site reads like typing in a terminal:
///
/// ```
/// # use hicli::cli;
/// let args = cli! { playback set-output --dry-run x "My Event" };
/// assert_eq!(args, ["playback", "set-output", "--dry-run", "x", "My Event"]);
/// ```
///
/// # Words are separated by whitespace, as in a shell
///
/// A **word** is a run of tokens that touch each other in the source: `cli!`
/// splits where you put a space or a line break, and nowhere else. So
/// `set-output`, `--dry-run`, `--since=-7`, `email,phone`, `a/b/c` and `./ev`
/// are each one word, and `a - b` is three. The table is ADR-017's:
///
/// | you write | argv |
/// |---|---|
/// | `playback set-output hdmi` | `playback`, `set-output`, `hdmi` |
/// | `--name="My Event"` | `--name=My Event` |
/// | `-- foo` | `--`, `foo` |
/// | `- 5` | `-`, `5` |
/// | `""` | the empty word |
/// | `"a""b"` | `ab` |
///
/// Within a word, each token contributes its text:
///
/// - an identifier or punctuation — as written;
/// - a string or raw string literal — its **value**, so a word with spaces is
///   written in double quotes: `"My Event"` → `My Event`;
/// - a char literal — its value: `'c'` → `c`;
/// - any other literal — **as written**: `0x10`, `1.50` and `5u8` stay
///   `0x10`, `1.50` and `5u8`.
///
/// ```
/// # use hicli::cli;
/// assert_eq!(cli! { --since=-7 --name="My Event" }, ["--since=-7", "--name=My Event"]);
/// assert_eq!(cli! { -- foo }, ["--", "foo"]);
/// assert_eq!(cli! { 0x10 }, ["0x10"]);
/// ```
///
/// A word forwarded by a `macro_rules!` keeps its spans and so stays one word
/// — [`cli_test!`] relies on this — and an `:expr` capture's invisible group is
/// flattened in place.
///
/// # What does NOT work
///
/// `cli!` still reads *source tokens*, so it is bound by Rust's lexer:
///
/// - `'My Event'` does **not** compile: Rust lexes a leading `'` as the start
///   of a lifetime (`'My`), not a quoted word. **Use double quotes**:
///   `"My Event"`.
/// - A **bracketed group** — `(a)`, `[a]`, `{a}` — is a compile error: brackets
///   are not words. Quote it: `"[a]"`.
/// - A **byte string** or **C string** (`b"a"`, `c"a"`) is a compile error:
///   argv words are strings. Write a `"string literal"`.
///
/// Where the front end gives tokens no source location (rust-analyzer's
/// proc-macro server may do this), touching cannot be seen, so every token is
/// its own word there; `cargo build` and `cargo test` always see locations.
///
/// The result is a `Vec<String>`, which plugs straight into
/// [`App::parse`](crate::App::parse).
pub use hicli_macros::cli;

// The derives emit `::hicli::…` paths, so that this crate can use them on its
// own types (`Shell` is a `#[derive(Choice)]`), it is its own extern crate.
extern crate self as hicli;

mod app;
mod bpaf_text;
mod choice;
mod command;
mod completion;
mod ending;
mod external;
mod help;
mod invocation;
mod macros;
mod stop;

pub mod arg;
pub mod outcome;
pub mod testing;

/// A one-page quick reference: every pattern, with a snippet that compiles.
///
/// This is `QUICKREF.md` from the repository.
#[doc = include_str!("../QUICKREF.md")]
pub mod quick_reference {}

#[doc(hidden)]
pub mod __private {
    //! Named by `#[derive(Arg)]`'s spelled expansion only; not API.
    pub use crate::private::{
        choice, choice_option, env, forget_seen, long_usage, missing, named, named_option,
        no_candidates, source, switch_usage, Complete, FieldFromOs, FieldFromStr, Forgets,
        FromStrOf, IsChoice, NotChoice, OsWordError, Probe, Remembers, SelfFromOs, SelfFromStr,
        Source,
    };
}
mod private;

pub use app::{exit_code_for, App};
#[doc(hidden)]
pub use command::__CurriedOver;
pub use command::{
    command, curried_command, external, group, group_args, Command, Curried, IntoCommand, Node,
    Partial,
};
#[allow(deprecated)]
pub use completion::UnknownShell;
pub use completion::{completion_script, Shell};
pub use ending::Captured;
pub use external::{ArgSchema, ArgSpec, ExternalCommand};
pub use invocation::Invocation;
pub use outcome::{Failure, IntoOutcome, Outcome, Success};
pub use stop::{Stop, UsageError};

// The trait and the derive that implements it, kept together on purpose: they
// share the name `Arg` across the type and macro namespaces, so one
// `use hicli::Arg;` imports both. The blank lines are a fence — rustfmt
// reorders within a contiguous block, and would otherwise sort them apart.
pub use arg::{
    complete_dirs, complete_files, complete_with, earlier, remember, Arg, ArgHelp, Candidate,
};

/// Implement [`Arg`](trait@Arg) for an argument type — and leave the type
/// exactly as it is.
///
/// It has three modes, chosen by the keys of `#[arg(…)]` and the type's shape
/// (ADR-016, ADR-018, ADR-019):
///
/// | on the type | mode |
/// |---|---|
/// | `positional`, `long` or `short` | **spelled**: one argument, one word |
/// | none; named fields; no `#[bpaf(…)]` anywhere | **composed**: a struct of argument types |
/// | otherwise | **bpaf mode**: `#[derive(Bpaf)]` spells it |
///
/// In **spelled mode** hicli spells a one-word type from `positional`,
/// `long`, `short` and its doc comment; in **composed mode** it composes the
/// fields' argument types; in **bpaf mode** `#[derive(Bpaf)]` on the same type
/// spells it and this derive calls the constructor that wrote. `#[arg(…)]`
/// goes on a type, never on a field, in every mode.
///
/// # Spelled mode
///
/// With `positional`, `long` or `short`, the derive spells the argument itself
/// — no `#[derive(Bpaf)]`, no direct `bpaf` dependency:
///
/// ```
/// // One import, two namespaces: the trait and this derive share the name
/// // `Arg` the way `group` the function and `#[group]` the attribute do, so a
/// // single `use hicli::Arg;` brings both into scope.
/// use hicli::{Arg, Choice};
/// # use hicli::bpaf::Parser;
///
/// /// The field a listing is sorted by.
/// #[derive(Debug, Clone, Copy, PartialEq, Choice)]
/// pub enum SortField { Bpm, Title }
///
/// /// Sort the listing by this field
/// #[derive(Debug, Clone, Arg)]
/// #[arg(long = "sort", short = 's', metavar = "FIELD")]
/// pub struct SortOpt(pub Option<SortField>);
///
/// /// Sort descending
/// #[derive(Debug, Clone, Arg)]
/// #[arg(long, short = 'd')]
/// pub struct Descending(pub bool);
///
/// /// An event id
/// #[derive(Debug, Clone, Arg)]
/// #[arg(positional = "ID")]
/// pub struct Id(pub String);
///
/// /// How many to take
/// #[derive(Debug, Clone, Arg)]
/// #[arg(long = "limit", short = 'l', metavar = "N")]
/// pub struct Limit(pub std::num::NonZeroUsize);
///
/// // The type's own rule: it wins over `NonZeroUsize`'s.
/// impl std::str::FromStr for Limit {
///     type Err = &'static str;
///     fn from_str(s: &str) -> Result<Self, Self::Err> {
///         s.parse().map(Limit).map_err(|_| "must be at least 1")
///     }
/// }
///
/// let s = <SortOpt as Arg>::parser().to_options().run_inner(&["-s", "bpm"][..]).unwrap();
/// assert_eq!(s.0, Some(SortField::Bpm));
/// let id = <Id as Arg>::parser().to_options().run_inner(&["e-17"][..]).unwrap();
/// assert_eq!(id.0, "e-17");
/// let e = <Limit as Arg>::parser().to_options().run_inner(&["-l", "0"][..]).unwrap_err();
/// assert_eq!(e.unwrap_stderr(), "couldn't parse `0`: `--limit`: must be at least 1");
/// ```
///
/// | key | meaning |
/// |---|---|
/// | `positional` / `positional = "KEY"` | a positional; its metavar is the value, or the type's ident in SCREAMING-KEBAB (`SortBy` → `SORT-BY`) |
/// | `long` / `long = "name"` | an option; a bare `long` is the ident in kebab-case (`SortBy` → `--sort-by`) |
/// | `short = 'c'` | an option's short name, alone or with `long` |
/// | `metavar = "M"` | an option's value name — required unless the value is a `bool`, which is a switch |
/// | `env = "VAR"` | an option's environment fallback, shown in help as `[env:VAR: N/A]`; parsed and named like the option; an exported empty variable is unset |
/// | `complete = f` / `files` / `dirs` | `f` is `fn(&str) -> Vec<Candidate>`, handed the raw word, or `fn(&str, Option<&D>) -> Vec<Candidate>`, also handed the argument type `D` parsed earlier ([when a completer fires](crate::arg#when-a-completer-fires)); `files`/`dirs` are the shell's own completion |
///
/// These six keys are all there is: a key is added when our analysis of
/// consumer code shows it is needed, not before. A fallback is an `Option`
/// defaulted where the value is used; a type that needs more — a fallback
/// shown in help, a guard — is spelled in bpaf mode, or by hand.
///
/// The type is a newtype, a struct with one named field, a struct with several
/// fields that implements `FromStr`, or a fieldless enum that derives
/// [`Choice`](trait@Choice). `Option<I>` is optional, `Vec<I>` repeats, and a
/// `bool` with a name is a switch. Each word is parsed after completion, so a
/// half-typed word still completes, and by the most specific `FromStr` there
/// is (ADR-018):
///
/// | the type | a word is parsed by |
/// |---|---|
/// | `T(I)`, `T { f: I }` | `T`'s own `FromStr` if it has one, else `I`'s, then wrapped |
/// | `T(Option<I>)`, `T(Vec<I>)` | `I`'s `FromStr`, per word; `T`'s own is never used |
/// | `T(PathBuf)` / `T(OsString)`, no `complete = f` | `T`'s `FromStr` (the word must be UTF-8), else the path as `bpaf` read it, non-UTF-8 kept |
/// | `T(Option<PathBuf>)` …, no `complete = f` | the path as `bpaf` read it |
/// | a struct with several fields | its own `FromStr`, on the one word |
/// | a [`Choice`](trait@Choice) enum | its `FromStr` |
///
/// **A parse error names the argument**, by its long name, else its short
/// one, or a positional's metavar — the spelling, not what was typed, so
/// `-l 0` above reports `--limit`. The error type must implement `Display`.
/// Write the message as what is wrong with the word, a phrase that reads after
/// the name: bpaf prints the word and hicli prints the name.
///
/// **The help row is the type's doc comment's first paragraph**, its lines
/// joined by a space. Everything after the first blank line is rustdoc only and
/// never printed. A doc comment where the type is *used* — on a field that
/// embeds it through `#[bpaf(external(…))]` — is never rendered either: the
/// row changes only through a command's `# Arguments` section (see
/// [`#[command]`](macro@command#overriding-an-arguments-help)) or a composed
/// struct's field doc comment (see [Composed mode](#composed-mode)).
///
/// **A [`Choice`](trait@Choice) completes and lists itself.** A choice inside
/// the type — or the enum itself, `#[derive(Choice, Arg)]` — offers its names,
/// with each variant's description, with no `complete` key, and its help row
/// ends with the names: `Sort the listing by this field [bpm, title]`. Don't
/// list them in the doc comment as well.
///
/// The derive writes three items: the snake_case constructor `#[derive(Bpaf)]`
/// would have written (`SortOpt` → `sort_opt()`, so `#[bpaf(external(sort_opt))]`
/// in a bpaf-mode struct still finds it), the [`Arg`](trait@Arg) impl calling
/// it, and an [`ArgHelp`] impl that builds the parser around a given help:
///
/// ```ignore
/// #[doc(hidden)]
/// pub fn sort_opt() -> impl ::hicli::bpaf::Parser<SortOpt> {
///     <SortOpt as ::hicli::ArgHelp>::parser_with_help("Sort the listing by this field")
/// }
/// #[automatically_derived]
/// impl ::hicli::Arg for SortOpt {
///     fn parser() -> impl ::hicli::bpaf::Parser<Self> { sort_opt() }
/// }
/// #[automatically_derived]
/// impl ::hicli::ArgHelp for SortOpt {
///     fn parser_with_help(help: &'static str) -> impl ::hicli::bpaf::Parser<Self> {
///         // `long("sort").short('s').help(…).argument::<String>("FIELD")`,
///         // the help row ending in `SortField`'s names, completed with them,
///         // parsed into a `SortField` with errors named `--sort`,
///         // `.optional()`, `.map(SortOpt)`
///     }
/// }
/// ```
///
/// A spelled type that also derives `Bpaf` defines that constructor twice
/// (E0428); remove `#[derive(Bpaf)]`.
///
/// `#[derive(Arg)]` writes a snake_case function beside the type (`SortOpt` →
/// `sort_opt()`). A command, helper or completer with that name in the same
/// module is E0428 *"the name `sort_opt` is defined multiple times"*, pointing
/// at the function with `#[derive(Arg)]` as the earlier definition. Rename the
/// type (`SortArgs`) or the function.
///
/// # Composed mode
///
/// A struct with named fields, no spelling key and no `#[bpaf(…)]` attribute
/// is a struct of argument types: every field's type implements
/// [`Arg`](trait@Arg), exactly as a command's parameter does, and the derive
/// composes their parsers with `construct!` in declaration order. A field's
/// help, completion and errors are its type's:
///
/// ```
/// use hicli::Arg;
/// # use hicli::bpaf::Parser;
///
/// /// Only tracks by this artist
/// #[derive(Debug, Clone, Arg)]
/// #[arg(long = "artist", metavar = "NAME")]
/// pub struct Artist(pub Option<String>);
///
/// /// Only tracks that were never played
/// #[derive(Debug, Clone, Arg)]
/// #[arg(long = "unplayed")]
/// pub struct Unplayed(pub bool);
///
/// /// Filters
/// #[derive(Debug, Clone, Arg)]
/// pub struct Filters {
///     pub artist: Artist,
///     /// Only tracks nobody has played yet
///     pub unplayed: Unplayed,
/// }
///
/// let f = <Filters as Arg>::parser().to_options().run_inner(&["--unplayed"][..]).unwrap();
/// assert!(f.unplayed.0 && f.artist.0.is_none());
/// ```
///
/// - **A field's doc comment overrides its type's help row**: its first
///   paragraph goes through [`ArgHelp::parser_with_help`], the struct-level
///   counterpart of a command's `# Arguments`, so one type can read
///   differently in each struct. A type that is not [`ArgHelp`] — one spelled
///   by `#[derive(Bpaf)]`, a composed one, a hand-written one — is E0277,
///   never silently ignored; a `//` comment says nothing.
/// - **The struct's doc comment is a section heading** over its rows (its
///   first paragraph, as `bpaf`'s derive renders a struct's doc). No doc
///   comment, no heading.
/// - **`Option<T>`** is a field as it is a parameter: `T`'s parser made
///   optional, for a `T` that is required.
/// - **Declare positionals last**, as for a command's parameters: a field
///   whose type takes a positional before one whose type is an option is a
///   compile error (ADR-022).
/// - **Alone in a command, no heading**: when the struct is a command's only
///   parsed parameter its heading is dropped, so its rows share "Available
///   options:" with `-h, --help`. Globals and group options keep it.
///
/// The derive sets [`Arg::OPTIONAL`] to the AND of the fields' (an
/// `Option<T>` field counts as optional): `Filters` above succeeds with none of
/// its options given, so `Option<Filters>` is a compile error, while
/// `Option<EventRef>` over two required positionals is `None` when both are
/// absent, `Some` when both are given, and an error when only one is.
///
/// It writes the snake_case constructor (`Filters` → `filters()`, so
/// `app! { globals: globals(), … }` and `#[bpaf(external(filters))]` find it)
/// and the [`Arg`](trait@Arg) impl calling it — not [`ArgHelp`]: a composite
/// has no row of its own. A struct that also derives `Bpaf` but carries no
/// `#[bpaf(…)]` attribute is composed too, and defines the constructor twice
/// (E0428): add a `#[bpaf(…)]` to keep bpaf mode, or drop `#[derive(Bpaf)]`.
///
/// `#[derive(Arg)]` writes a snake_case function beside the type (`Filters` →
/// `filters()`). A command, helper or completer with that name in the same
/// module is E0428 *"the name `filters` is defined multiple times"*, pointing
/// at the function with `#[derive(Arg)]` as the earlier definition. Rename the
/// type (`FilterArgs`) or the function.
///
/// # bpaf mode
///
/// Without `positional`, `long` or `short`, on a type with `#[bpaf(…)]`
/// attributes (or one that is not a named-field struct), the derive says
/// nothing about spelling — the metavar, positional-vs-option, guards and
/// fallbacks all stay in `#[derive(Bpaf)]`, which needs a direct
/// `bpaf = "0.9"` dependency because its expansion names `::bpaf::…` paths.
/// This is the form for what spelled and composed types do not cover — guards,
/// `some`, a fallback shown in help:
///
/// ```
/// use hicli::bpaf::{Bpaf, Parser};
/// use hicli::Arg;
///
/// #[derive(Debug, Clone, Bpaf, Arg)]
/// pub struct Filters {
///     /// Only tracks by this artist
///     #[bpaf(long, argument("NAME"))]
///     pub artist: Option<String>,
///     /// Only tracks that were never played
///     #[bpaf(long)]
///     pub unplayed: bool,
/// }
///
/// let f = <Filters as Arg>::parser()
///     .to_options()
///     .run_inner(&["--unplayed"][..])
///     .expect("parses");
/// assert!(f.unplayed);
/// ```
///
/// | From | Becomes |
/// |---|---|
/// | the type's ident, snake_cased (`EventRef` → `event_ref`, `HTTPServer` → `http_server`) | the constructor the impl calls — the one `#[derive(Bpaf)]` wrote |
/// | `#[arg(complete = <path>)]` | a dynamic completer, through [`complete_with`] |
/// | `#[arg(complete = files)]` / `#[arg(complete = dirs)]` | the shell's own completion, through [`complete_files`] / [`complete_dirs`] |
/// | `#[arg]`, or no attribute at all | nothing — the constructor, unwrapped |
///
/// The bare words `files` and `dirs` are read as the shorthands **before** they
/// are read as paths, so a function of your own that is genuinely called `files`
/// has to be named as one: `self::files`.
///
/// In bpaf mode the help is `bpaf`'s: a field's doc comment is its row, and
/// the type's own doc comment is a section heading. The type does not
/// implement [`ArgHelp`], so a command cannot override its help.
///
/// ## What it writes
///
/// **Your type, untouched**, and one impl beside it:
///
/// ```ignore
/// #[automatically_derived]
/// impl ::hicli::Arg for Id {
///     fn parser() -> impl ::hicli::bpaf::Parser<Self> {
///         ::hicli::complete_with(id(), complete_ids)
///     }
/// }
/// ```
///
/// It is plain Rust calling this crate's public API — the helper as a
/// **function**, never as a method — so a type whose parser outgrows the derive
/// writes the same impl by hand and loses nothing.
///
/// ## The completer filters
///
/// `bpaf` passes a completer's output through unfiltered: it filters its own
/// flag names, not your candidates, in both modes. In bpaf mode `complete_ids`
/// above is handed the value that **already parsed** and must drop everything
/// that does not match it. The [`arg`] module docs spell out when it is called
/// at all — for a `String` on every keystroke, for a validated type never on
/// the empty word. (A spelled type's completer is handed the raw word, so it
/// fires on every keystroke.)
///
/// ## A missing `#[derive(Bpaf)]` looks like this
///
/// The impl calls `id()`, and nothing else writes that function, so a type that
/// derives `Arg` without `Bpaf` (and without a spelling key) fails with rustc's
/// ordinary
///
/// ```text
/// error[E0425]: cannot find function `id` in this scope
/// ```
///
/// pointing at the type's own ident — because that is where the call is spanned.
/// Deliberate: the answer is to add `#[derive(Bpaf)]`, spell the type with
/// `#[arg(positional|long|short …)]`, or write `fn id()` yourself, and rustc
/// says which name is missing better than any wrapper message would.
///
/// # Rejections
///
/// Each of these is a compile error pointing at the token to change:
///
/// - **any `#[arg(…)]` key but `positional`, `long`, `short`, `metavar`,
///   `env` and `complete`**, or one of them twice;
/// - **`env`** on a positional, on a switch, without `long`/`short` (in bpaf
///   and composed mode too), or naming no variable (empty, with whitespace or
///   an `=`);
/// - in spelled mode: **no doc comment, or a blank one**; `positional` with
///   `long`/`short`; a positional `bool`; `metavar` on a `bool` or with
///   `positional`; an option with a value but no `metavar`; `Option<bool>` /
///   `Vec<bool>`; `complete` on a `bool`; a bad `short` or an empty `long`; a
///   unit struct or an enum with data; any `#[bpaf(…)]` attribute; an enum
///   that is not a [`Choice`](trait@Choice) (E0277); a struct with several
///   fields that does not implement `FromStr` (E0277); a newtype where neither
///   the type nor its field implements `FromStr` (E0599, with notes naming
///   both bounds, `Wrap: FromStr` and `Opaque: FromStr`: ``the method
///   `parse_word` exists for reference
///   `&hicli::__private::FromStrOf<Wrap, Opaque>`, but its trait bounds were
///   not satisfied``); a `FromStr` whose error is not
///   `Display` (E0277); a completer that is not `fn(&str) -> Vec<Candidate>`
///   (a type error);
/// - **`#[arg(…)]` on a field**, in any mode — spell the value on a newtype
///   and make that the field's type;
/// - in composed mode: **`#[cfg]` or `#[cfg_attr]` on a field** (the
///   composition names every field); **`Option<Option<T>>`**;
/// - in composed mode: **no fields**; `complete` (each field completes
///   through its own type); `metavar`; a field whose type is not an
///   [`Arg`](trait@Arg) (E0277, on the field's type); a field doc comment on a
///   type that is not [`ArgHelp`] (E0277);
/// - in bpaf and composed mode: **`metavar` alone** — it names an option's
///   value, so it goes with `long` or `short`;
/// - **a second `#[arg(…)]` attribute** — one attribute, one answer; two would
///   leave *which completer is this?* unanswerable from the source;
/// - in bpaf mode, **`complete` on a struct with more than one field, or on an
///   enum** — a completer on the whole value is handed the *built* value, so it
///   cannot tell which field is being completed and never fires while another
///   field is mid-word. Make the value a newtype and complete that, or complete
///   the field itself with `bpaf`'s own `#[bpaf(complete(f))]`;
/// - **a union, or a generic type** — an argument type is concrete.
pub use hicli_macros::Arg;

// The trait and its derive, fenced the same way as `Arg`'s: they share the
// name `Choice` across the type and macro namespaces, so one
// `use hicli::Choice;` imports both.
pub use choice::{complete_choice, Choice, UnknownChoice};

/// Implement [`Choice`](trait@Choice), [`FromStr`](std::str::FromStr) and
/// [`Display`](std::fmt::Display) for an enum whose variants are a fixed set of
/// words — and leave the enum exactly as it is.
///
/// ```
/// // One import, two namespaces, as for `Arg`: the trait and the derive.
/// use hicli::{complete_choice, Choice};
///
/// /// What to sort by.
/// #[derive(Debug, Clone, Copy, PartialEq, Eq, Choice)]
/// pub enum SortKey {
///     /// Beats per minute
///     Bpm,
///     PlayCount,
///     #[choice(name = "by-artist")]
///     Artist,
/// }
///
/// assert_eq!("play-count".parse::<SortKey>(), Ok(SortKey::PlayCount));
/// assert_eq!(SortKey::Artist.to_string(), "by-artist");
/// assert_eq!(SortKey::Bpm.description(), Some("Beats per minute"));
/// assert_eq!(
///     "Bpm".parse::<SortKey>().unwrap_err().to_string(),
///     "expected `bpm`, `play-count` or `by-artist`; did you mean `bpm`?"
/// );
/// assert_eq!(
///     complete_choice::<SortKey>("b"),
///     [
///         ("bpm".to_string(), Some("Beats per minute".to_string())),
///         ("by-artist".to_string(), None),
///     ]
/// );
/// ```
///
/// # What it reads
///
/// | From | Becomes |
/// |---|---|
/// | each variant's ident, kebab-cased (`PlayCount` → `play-count`, `HTTPServer` → `http-server`, `Mp3` → `mp3`) | the word that spells it — [`Choice::name`], matched by `FromStr`, printed by `Display` |
/// | `#[choice(name = "…")]` on a variant | that word instead |
/// | the first paragraph of a variant's doc comment, its lines trimmed and joined by a space | [`Choice::description`] — shown beside the name when completing; `None` without one |
/// | the variants, in declaration order | [`Choice::VARIANTS`] — the order the error lists them and [`complete_choice`] offers them |
///
/// Matching is **exact and case-sensitive**: `Bpm` is not `bpm`. The error's
/// suggestion is not — `Bpm` is answered with *did you mean `bpm`?* — and
/// otherwise suggests a name one edit away (two from six letters; a swapped
/// pair of letters is one edit). Explicit discriminants are
/// allowed and play no part.
///
/// # What it writes
///
/// **Your enum, untouched**, and three impls beside it:
///
/// ```ignore
/// #[automatically_derived]
/// impl ::hicli::Choice for SortKey {
///     const VARIANTS: &'static [Self] = &[SortKey::Bpm, SortKey::PlayCount, SortKey::Artist];
///     fn name(&self) -> &'static str {
///         match self { SortKey::Bpm => "bpm", SortKey::PlayCount => "play-count", SortKey::Artist => "by-artist" }
///     }
///     fn description(&self) -> ::core::option::Option<&'static str> {
///         match self {
///             SortKey::Bpm => ::core::option::Option::Some("Beats per minute"),
///             SortKey::PlayCount => ::core::option::Option::None,
///             SortKey::Artist => ::core::option::Option::None
///         }
///     }
/// }
/// #[automatically_derived]
/// impl ::core::str::FromStr for SortKey {
///     type Err = ::hicli::UnknownChoice;
///     fn from_str(s: &str) -> ::core::result::Result<Self, Self::Err> {
///         match s {
///             "bpm" => ::core::result::Result::Ok(SortKey::Bpm),
///             "play-count" => ::core::result::Result::Ok(SortKey::PlayCount),
///             "by-artist" => ::core::result::Result::Ok(SortKey::Artist),
///             _ => ::core::result::Result::Err(::hicli::UnknownChoice::new::<Self>(s)),
///         }
///     }
/// }
/// #[automatically_derived]
/// impl ::core::fmt::Display for SortKey {
///     fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
///         f.write_str(<Self as ::hicli::Choice>::name(self))
///     }
/// }
/// ```
///
/// Because it writes `FromStr` and `Display`, an enum that also implements
/// either by hand fails with rustc's E0119, *conflicting implementations*.
/// Write the [`Choice`](trait@Choice) impl by hand instead — it is the plain
/// Rust above, calling [`UnknownChoice::new`].
///
/// A choice is a value. It becomes an [`Arg`](trait@Arg) — one a command can
/// take as a parameter — when [`#[derive(Arg)]`](derive@Arg) also says where
/// it goes on the command line, and it then completes its names on its own:
///
/// ```ignore
/// /// What to sort by
/// #[derive(Debug, Clone, Copy, PartialEq, Choice, Arg)]
/// #[arg(positional = "KEY")]
/// pub enum SortKey { /* … */ }
/// ```
///
/// A spelled newtype around a choice (`struct SortOpt(Option<SortKey>)` with
/// `#[arg(long = "sort", metavar = "KEY")]`) completes the same way. Without
/// `#[derive(Arg)]`, a command cannot take the enum directly; see the
/// [`Choice`](trait@Choice) docs for the [`complete_choice`] chain to write by
/// hand.
///
/// # Rejections
///
/// Each of these is a compile error pointing at the token to change:
///
/// - **a struct or a union** — a choice is an enum;
/// - **a variant with fields** — a choice is one of a fixed set of words, with
///   nothing after it;
/// - **an enum with no variants** — there would be nothing to type;
/// - **generics or a where clause** — a choice is concrete;
/// - **two variants spelled the same** — named or derived, pointing at the
///   second;
/// - **a name that is empty, contains whitespace or starts with `-`** —
///   including a derived one (`_Hidden` would be `--hidden`);
/// - **anything in `#[choice(…)]` but one `name = "…"`**, or a second
///   `#[choice]` on the same variant;
/// - **`#[choice]` on the enum itself** — it goes on a variant.
pub use hicli_macros::Choice;
