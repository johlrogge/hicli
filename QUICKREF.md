# hicli quick reference

One page for an agent (or a busy human) who knows clap. Every `rust` block is a
doctest, so it compiles as written; `# ` lines are hidden boilerplate. The long
version is `README.md`; the design is in `docs/adr/`.

## 1. App skeleton

```toml
[dependencies]
hicli = "0.9"   # that is all: no bpaf line needed
```

```rust,no_run
use hicli::{app, command, App, Arg, Failure};
use std::process::ExitCode;

/// The node to talk to
#[derive(Debug, Clone, Arg)]
#[arg(long = "node", metavar = "HOST", env = "PLAYR_NODE")]
pub struct Globals(pub Option<String>);

pub struct Ctx { node: String }

/// Check that the node answers
#[command]
fn ping(ctx: &Ctx) {
    println!("pong from {}", ctx.node);
}

// Runs once, after parsing, before any command. Keep it cheap.
fn mk_ctx(g: Globals) -> Result<Ctx, Failure> {
    Ok(Ctx { node: g.0.unwrap_or_else(|| "localhost".into()) })
}

fn app() -> App<Globals, Ctx> {
    app! { globals: globals(), commands: [ping] }
        .about("playr: control the music player")
        .version(env!("CARGO_PKG_VERSION"))
}

fn main() -> ExitCode {
    app().run(mk_ctx) // returns the code; never calls process::exit
}
```

- `commands: [..]` takes bare names: a command fn or a `#[group]` module.
- Exit codes: `0` ok and `--help`, `1` runtime failure, `2` usage error.
- No globals: `globals: hicli::bpaf::pure(())`, and `App<(), Ctx>`.
- `run` prints the binary's own name in usage lines; tests use `.bin_name("playr")`.
- clap: `#[derive(Parser)]` + `enum Commands` + `match` become `app!`.

## 2. A command is a documented function

The first doc paragraph is the help, the rest is details, and `# Examples` is a footer.
A doc comment is required. `set_output` is `set-output`, or `#[command(name = "..")]`.
The fn stays plain Rust and stays callable. `&Ctx` goes last, or is omitted.

````rust
# use hicli::command;
# struct Ctx;
/// Remove stale files from the library
///
/// Deletes nothing outside the library directory.
///
/// # Examples
///
/// ```sh
/// playr prune
/// ```
#[command(alias = "gc")]
fn prune(ctx: &Ctx) -> std::io::Result<()> {
    std::fs::read_dir(".")?; // `?` works: any error becomes a failure, exit 1
    Ok(())
}
# fn main() { prune(&Ctx).unwrap(); } // still just a function
````

`--help` ends with the footer, after the options:

```text
Examples:
  playr prune
```

- Return `()`, `Outcome`, `io::Result<()>`, `anyhow`/`color_eyre::Result<()>` or
  `Result<(), Box<dyn Error>>`. The message is the chain, `outer: mid: root`.
- Refuse with a message: `Err(Failure::runtime(".."))` exits 1 (the command ran and refused), `Err(Failure::usage(".."))` exits 2 (the invocation was wrong). `Err("..".into())` is `runtime`. Exit code n: `Ok(Success::code(n))`.
- clap: variant + `about` + `match` arm become one fn.

## 3. Groups, aliases, default, currying

A group is a module; its children are the marked items in it, in source order.

```rust
# use hicli::{app, command, group, App, Arg};
# use hicli::bpaf::pure;
# struct Ctx;
# /// A source on the node
# #[derive(Debug, Clone, Arg)]
# #[arg(positional = "SOURCE")]
# pub struct SourceName(pub String);
/// Playback control
#[group(alias = "pb")]
mod playback {
    use super::*;

    /// Stop playback
    #[command(alias = "halt")]
    pub fn stop(ctx: &Ctx) {}

    /// Dump internals (parses, but is not in help or completion)
    #[command(hide)]
    pub fn debug(ctx: &Ctx) {}

    /// Show the player's state: bare `playback` runs this
    #[command(default)]
    pub fn status(ctx: &Ctx) {}
}

/// Music sources: `source bandcamp check-updates`
#[group(args = SourceName)]
mod source {
    use super::*;

    /// List the sources (a fixed sibling: takes no source name)
    #[command]
    pub fn list(ctx: &Ctx) {}

    /// Check a source for stale items (receives the group's `SourceName`)
    #[command(curried)]
    pub fn check_updates(s: SourceName, ctx: &Ctx) {}
}

fn main() {
    let _app: App<(), Ctx> = app! { globals: pure(()), commands: [playback, source] };
}
```

- A group in its own file: `/// doc` + `#[group] pub mod library;`, at the top level of
  a file (never inside an inline module). The same keys apply.
- `#[group(curried = T)]` is a group nested in a curried slot: every child is curried
  over the same `T`. The curried value is the command's first owned parameter.
- A default: at most one per group, never top level, no alias or `hide`, positionals
  last. With a positional, `search jazz` runs the default with `jazz`; a named sibling
  wins its own word.
- `source bandcamp` alone: ``expected a command after `bandcamp`: `check-updates` ``.
- Per-group options (clap's `global = true` on a subcommand): `#[group(args = Opts)]`
  with an `Opts` that has no positional, a composed struct of options. Each
  `#[command(curried)]` takes `Opts` first. They are accepted anywhere after the group's
  name, never before it; help lists `Commands taking [--dry-run] [--depth=N]:`. Fixed
  siblings don't take them: `` `library list` does not accept `[--dry-run] [--depth=N]` ``.
  They are parsed before the commands, so a command option spelled like one of them
  never reaches the command (top-level globals likewise). ADR-020.
- clap: nested `enum Subcommand` becomes `#[group] mod`; `visible_alias` becomes `alias`.

```rust
# use hicli::{app, cli, command, group, App, Arg};
# use hicli::bpaf::pure;
# struct Ctx;
/// Show what would change, change nothing
#[derive(Debug, Clone, Arg)]
#[arg(long = "dry-run")]
pub struct DryRun(pub bool);

/// How many levels to walk
#[derive(Debug, Clone, Arg)]
#[arg(long = "depth", metavar = "N")]
pub struct Depth(pub Option<u32>);

#[derive(Debug, Clone, Arg)]
pub struct LibraryOpts {
    pub dry_run: DryRun,
    pub depth: Depth,
}

/// The library: `library --dry-run sync`, `library sync --depth 3`
#[group(args = LibraryOpts)]
mod library {
    use super::*;

    /// List the library's roots (a fixed sibling: takes no options)
    #[command]
    pub fn list(ctx: &Ctx) {}

    /// Sync the library (receives the group's `LibraryOpts`)
    #[command(curried)]
    pub fn sync(o: LibraryOpts, ctx: &Ctx) {}
}

fn main() {
    let app = || -> App<(), Ctx> { app! { globals: pure(()), commands: [library] } };
    assert!(app().parse(cli! { library sync --dry-run }).is_ok());
    assert!(app().parse(cli! { library --dry-run sync }).is_ok());
}
```

## 4. An argument is a type

A parameter is a type that parses itself and names itself in help and errors.
`fn create(name: String)` is a compile error by design:

```text
/// create a thing
#[command]
fn create(name: String, ctx: &Ctx) {}   // error[E0277]: `String` is not a hicli argument type
```

Spell it with `#[derive(Arg)]` and `#[arg(..)]` on the type, never on a field. The
type's doc comment's first paragraph is its help row in every command that takes it.

| key | meaning |
|---|---|
| `positional = "NAME"` | a positional. Bare `positional` is the ident: `SortBy` is `SORT-BY` |
| `long = "name"`, `short = 'c'` | an option, alone or together. Bare `long` is `--sort-by` |
| `metavar = "N"` | the option's value name. Required, except for a `bool` switch |
| `env = "VAR"` | environment fallback, shown in help; an exported empty variable is unset. Options with a value only |
| `missing = "hint"` | a line after bpaf's "expected …" when this argument is missing, alternatives included (section 10). A string literal; required arguments only |
| `complete = f` / `files` / `dirs` | completion (section 9) |

What is inside decides the rest: `T(Option<V>)` is optional, `T(Vec<V>)` repeats
(zero or more), `T(bool)` with a name is a switch, anything else is one word.

```rust
use hicli::{command, Arg, bpaf::Parser};
use std::{num::NonZeroUsize, path::PathBuf, str::FromStr};

/// How many to take
#[derive(Debug, Clone, Copy, Arg)]
#[arg(long = "limit", short = 'l', metavar = "N")]
pub struct Limit(pub NonZeroUsize);

// The type's own FromStr wins over NonZeroUsize's. Its error is a phrase that
// reads after the argument's name.
impl FromStr for Limit {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(Limit).map_err(|_| "must be at least 1")
    }
}

/// Camelot key, e.g. 8A
#[derive(Debug, Clone, Arg)]
#[arg(long = "key", metavar = "KEY")]
pub struct Key(pub String);
// `Err` is any `Display`: a `String` can name the value.
impl FromStr for Key {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let n = s.trim_end_matches(['A', 'B']);
        match n.parse::<u8>() {
            Ok(1..=12) => Ok(Key(s.into())),
            _ => Err(format!("{n} is not a Camelot number (1-12)")),
        }
    }
}

/// Only tracks added in the last DAYS days, e.g. -7
#[derive(Debug, Clone, Arg)]
#[arg(long = "added", metavar = "DAYS")]
pub struct Added(pub Option<NonZeroUsize>);

/// Audio files to import: a plain `Vec<PathBuf>`, as one type
#[derive(Debug, Clone, Arg)]
#[arg(positional = "FILE", complete = files)]
pub struct Inputs(pub Vec<PathBuf>);

/// List tracks
#[command]
fn list(limit: Option<Limit>, key: Option<Key>, added: Added, files: Inputs) {}

fn main() {
    let e = <Limit as Arg>::parser().to_options().run_inner(&["-l", "0"][..]).unwrap_err();
    assert_eq!(e.unwrap_stderr(), "couldn't parse `0`: `--limit`: must be at least 1");
    assert_eq!(<Key as Arg>::parser().to_options().run_inner(&["--key", "13A"][..]).unwrap_err().unwrap_stderr(), "couldn't parse `13A`: `--key`: 13 is not a Camelot number (1-12)");
    let i = <Inputs as Arg>::parser().to_options().run_inner(&["a.flac", "b.flac"][..]).unwrap();
    assert_eq!(i.0.len(), 2);
}
```

- Which `FromStr` parses a word: `T(V)` uses `T`'s own if it has one, else `V`'s;
  `T(Option<V>)` and `T(Vec<V>)` use `V`'s. A struct with several fields is one word and
  needs its own `FromStr`.
- Errors name the spelling. From the environment:
  ``couldn't parse: `--node` from `$PLAYR_NODE`: ..``, never echoing the value. `--help`
  prints a set variable's value, so no secrets in `env` options.
- Values that start with `-` are written glued: `--added=-7`. `--added -7` is an error.
- clap: `value_parser` becomes `FromStr`; `#[arg(env)]` becomes `env`.

## 5. `Option<T>`: "T, if given"

In a command's parameters or a composed struct's fields, `Option<T>` is `T`'s parser
made optional; `T` keeps its own `FromStr`, help and completion. In section 4,
`limit: Option<Limit>` is that, and its usage reads `list [--limit=N]`.

- `Option<T>` at the use is the default form: `T` stays required wherever it is not wrapped.
- Optional at every use (a filter, a query, a global)? Hold the `Option` inside, as
  `Added(Option<V>)` does; `V`'s `FromStr` parses.
- `Option<T>` of an already-optional `T` is a compile error (E0080, "`..` succeeds when
  its argument is absent"): `Option<Added>`, `Option<Option<T>>`, an `Option` of a switch,
  a `Vec` or an all-optional struct. An `Option` of a composite with required fields is
  all-or-nothing: one word of two is an error, not `None`.
- clap: `Option<T>` fields. `default_value` has no key: default in the body or `mk_ctx`.

## 6. `Choice`: a fixed set of words

`#[derive(Choice)]` makes a fieldless enum a set of kebab-case words (`PlayCount` is
`play-count`; `#[choice(name = "..")]` on a variant renames). With `#[derive(Arg)]` it is
itself an argument: it parses, completes (each variant's doc is its description) and
ends its help row with the names, so do not list them in the doc comment.

```rust
use hicli::{Arg, Choice};

/// What to sort by
#[derive(Debug, Clone, Copy, PartialEq, Choice, Arg)]
#[arg(positional = "KEY")] // or: #[arg(long = "by", metavar = "KEY")]
pub enum SortKey {
    /// Beats per minute
    Bpm,
    /// Track title
    Title,
    /// Artist name
    Artist,
}

fn main() {
    let e = "bmp".parse::<SortKey>().unwrap_err();
    assert_eq!(e.to_string(), "expected `bpm`, `title` or `artist`; did you mean `bpm`?");
}
```

```text
$ playr sort bmp
Error: couldn't parse `bmp`: `KEY`: expected `bpm`, `title` or `artist`; did you mean `bpm`?

Usage: playr sort KEY
```

clap: `#[derive(ValueEnum)]`.

## 7. Composed structs and globals

A struct with named fields, no `#[arg(..)]` keys and no `#[bpaf(..)]` is composed from
its fields' types: each is an argument type, or `Option` of one. A field's doc comment
replaces its type's help row. The struct's doc comment is a heading above the rows.
Positional fields go last. Globals are the same: one is a spelled newtype (section 1),
several are a composed struct. They are accepted before or after the subcommand.

```rust
# use hicli::{app, command, App, Arg};
/// The node to talk to
#[derive(Debug, Clone, Arg)]
#[arg(long = "node", metavar = "HOST", env = "PLAYR_NODE")]
pub struct Node(pub Option<String>);

/// Print more
#[derive(Debug, Clone, Arg)]
#[arg(short = 'v', long = "verbose")]
pub struct Verbose(pub bool);

/// Global options
#[derive(Debug, Clone, Arg)]
pub struct Globals {
    /// Defaults to localhost
    pub node: Node,
    pub verbose: Verbose,
}

# pub struct Ctx;
# /// Check that the node answers
# #[command]
# fn ping(ctx: &Ctx) {}
fn main() {
    let _app: App<Globals, Ctx> = app! { globals: globals(), commands: [ping] };
}
```

A command takes a composed struct as one parameter (`fn export(a: ExportArgs)`). As its
only parameter, the struct's heading is dropped and its rows join `-h, --help` under
"Available options:"; beside other parameters it keeps the heading. A
fallback is an `Option` defaulted in `mk_ctx`. clap: `#[command(flatten)]` is a composed
struct; `global = true` is `globals:`.

## 8. Per-command help override: `# Arguments`

A type's help is written once. One command can say something more specific in an
`# Arguments` section: `` * `param` - help `` (a `-` bullet works; an entry may continue
on indented lines). It is not printed as details, and only that help row changes.

```rust
# use hicli::{command, Arg, Failure, Outcome};
# struct Ctx;
# /// Do not ask for confirmation
# #[derive(Debug, Clone, Arg)]
# #[arg(short = 'y', long = "yes")]
# pub struct Yes(pub bool);
/// Permanently delete everything in the archive
///
/// # Arguments
///
/// * `yes` - Confirm: the files cannot be recovered
#[command]
pub fn empty(yes: Yes, ctx: &Ctx) -> Outcome {
    if !yes.0 {
        return Err(Failure::usage("this cannot be undone: pass --yes to confirm"));
    }
    Ok(())
}
# fn main() {}
```

An entry is a compile error for a `#[derive(Bpaf)]` type, a composed struct, the `&Ctx`, a curried
value, an unknown name, a group or a `#[command(default)]`.

## 9. Completion

Completion belongs to the type and is inherited by every command that takes it. `files`
and `dirs` hand paths to the shell. `complete = f` takes `fn(&str) -> Vec<Candidate>`,
is given the raw word on every keystroke, and **must filter by prefix itself**. A
`Choice` needs no key. Command names complete by themselves.

```rust
# use hicli::{command, Arg, Candidate};
/// A source on the node
#[derive(Debug, Clone, Arg)]
#[arg(positional = "SOURCE", complete = complete_sources)]
pub struct SourceName(pub String);

fn complete_sources(typed: &str) -> Vec<Candidate> {
    let all = ["bandcamp", "beatport", "upload"];
    all.into_iter().filter(|s| s.starts_with(typed)).map(|s| (s.to_string(), None)).collect()
}

/// A shell to print completions for
#[derive(Debug, Clone, Arg)]
#[arg(positional = "SHELL")]
pub struct ShellArg(pub hicli::Shell); // a Choice: bash, zsh, fish

/// Print the shell completion script
#[command(hide)]
fn generate_completions(shell: ShellArg) {
    print!("{}", hicli::completion_script(shell.0, "playr"));
}
# fn main() {}
```

Install with `playr generate-completions zsh > ~/.zfunc/_playr`. clap: `clap_complete`.

**A completer may read an earlier argument** (ADR-024): `complete = f` also takes
`fn(&str, Option<&D>) -> Vec<Candidate>`, where `D` is an argument type that is `Clone`.
Every spelled and composed `#[derive(Arg)]` type that is `Clone` records its value as it
parses, so `--node prod play <TAB>` completes the tracks on `prod`:

```rust
# use hicli::{app, cli, command, App, Arg, Candidate};
# pub struct Ctx;
/// The node to run on
#[derive(Debug, Clone, Arg)]
#[arg(long = "node", metavar = "NODE")]
pub struct Node(pub String);

/// Global options
#[derive(Debug, Clone, Arg)]
pub struct Globals { node: Option<Node> }

/// A track on the node
#[derive(Debug, Arg)]
#[arg(positional = "TRACK", complete = tracks)]
pub struct Track(pub String);

fn tracks(typed: &str, node: Option<&Node>) -> Vec<Candidate> {
    let all: &[&str] = match node.map(|n| n.0.as_str()) {
        Some("prod") => &["intro", "outro"],
        _ => &[], // no --node yet: nothing to offer
    };
    all.iter().filter(|t| t.starts_with(typed)).map(|t| (t.to_string(), None)).collect()
}

/// Play a track
#[command]
fn play(track: Track, ctx: &Ctx) { let _ = (track, ctx); }

let app = || -> App<Globals, Ctx> {
    app! { globals: <Globals as Arg>::parser(), commands: [play] }
};
assert_eq!(app().complete(cli! { --node prod play "" }), ["intro", "outro"]);
assert!(app().complete(cli! { play "" }).is_empty());
```

- **Order.** bpaf evaluates the globals, then a curried group's `args`, then the
  command's options, then its positionals — and keeps going past one that failed. A
  completer sees what was evaluated before it.
- **`None` unless parsed before this word**: left out, not parsable, or after the word
  being completed are all `None`. A whole composed `Globals` is `Some` once its required
  fields parsed.
- **Parse-scoped.** Every parse starts with nothing recorded and forgets it all at its
  end; within one parse, the last write wins.
- **By hand:** wrap a hand-written parser in `hicli::remember(parser)` to record it, and
  read it in a completer with `hicli::earlier(|node: Option<&Node>| …)`. bpaf-mode
  types (`#[derive(Bpaf, Arg)]`) record nothing.

## 10. Testing, in-process

No subprocess, no golden files. `App::parse` returns `(globals, Invocation)` or a `Stop`:
`Stop::Usage(UsageError)` for a usage error, `Stop::Output(..)` for `--help`, `--version` and
completion (bpaf's own). `e.exit_code()` is 2 for usage and 0 for output; `unwrap_stderr()`
is the error exactly as `run` prints it (minus `Error: `), `unwrap_stdout()` the help.
`cli!` turns typed words into an argv (whitespace separates words; `"My Event"` is one).
`cli_test!` writes one `#[test]` a line.

A usage error prints bpaf's message, one line per `missing` hint, hicli's `did you mean`
on a line of its own (only where bpaf suggested nothing, at the top level or in a group), a
blank line, and the usage line of the command the parse reached:

```text
$ mdma queue r
Error: expected `COMMAND ...`, got `r`. Pass `--help` for usage information
did you mean `rm`?

Usage: mdma queue COMMAND ...
```

Each part is a value too, so assert one fact at a time:

| `UsageError::` | gives |
|---|---|
| `message()` | bpaf's sentence: `` expected `NAME`, pass `--help` for usage information `` |
| `suggestion()` | hicli's `did you mean`: `Some("rm")`, `None` when bpaf suggested |
| `command()` | the deepest command reached: `["playback", "set-output"]`, empty at the top |
| `usage()` | its usage line: `"Usage: playr playback set-output NAME"` |
| `hints()` | the `missing = ".."` lines of the arguments bpaf expected |
| `into_bpaf()` / `as_bpaf()` | bpaf's `ParseFailure`, untouched |

A command's `Failure::Usage` is printed the same way, with that command's usage line.

`missing = ".."` says what to do when a required spelled argument is absent. The App adds
it after the parse, so in an alternation every branch bpaf names gets its line, and the
type's parser run on its own shows bpaf's message only:

```rust
# use hicli::{app, cli, command, App, Arg, Stop};
# use hicli::bpaf::{construct, pure, Parser};
# struct Ctx;
/// A content hash, or `-` for stdin
#[derive(Debug, Clone, Arg)]
#[arg(positional = "HASH", missing = "`-` reads hashes from stdin")]
pub struct Hash(pub String);

/// How many recent plays
#[derive(Debug, Clone, Arg)]
#[arg(long = "recent", metavar = "N", missing = "give how many plays to show")]
pub struct Recent(pub u32);

/// Which plays: a hash, or the most recent
#[derive(Debug, Clone)]
pub enum Which { Hash(Hash), Recent(Recent) }
impl Arg for Which {
    fn parser() -> impl Parser<Self> {
        let hash = <Hash as Arg>::parser().map(Which::Hash);
        let recent = <Recent as Arg>::parser().map(Which::Recent);
        construct!([hash, recent])
    }
}

/// show plays
#[command]
fn plays(which: Which, ctx: &Ctx) {}

# fn main() {
let app: App<(), Ctx> = app! { globals: pure(()), commands: [plays] };
let Err(Stop::Usage(e)) = app.bin_name("mdma").parse(cli! { plays }) else { panic!() };
assert_eq!(e.hints(), ["`-` reads hashes from stdin", "give how many plays to show"]);
assert_eq!(
    e.to_string(),
    "expected `HASH` or `--recent=N`, pass `--help` for usage information\n\
     `-` reads hashes from stdin\n\
     give how many plays to show\n\
     \n\
     Usage: mdma plays (HASH | --recent=N)"
);
# }
```

- The hint matches bpaf's item: `HASH`, `--recent=N`; a metavar that is not all capitals
  is bpaf's `<meta>`. bpaf names at most two alternatives, so a third's hint is not shown.
- Refused at compile time on a switch, an `Option`/`Vec` inside, and a composed struct.

```rust
# use hicli::{app, cli, cli_test, command, App, Arg, Stop};
# use hicli::bpaf::pure;
# struct Ctx;
# /// An audio output device
# #[derive(Debug, Clone, Arg)]
# #[arg(positional = "NAME")]
# pub struct Output(pub String);
# /// Select an audio output device
# #[command]
# fn set_output(output: Output, ctx: &Ctx) {}
fn app() -> App<(), Ctx> {
    app! { globals: pure(()), commands: [set_output] }
}

cli_test! {
    app: app();
    needs_a_name: { set-output } => |r| {
        let Err(Stop::Usage(e)) = r else { panic!("a usage error") };
        assert_eq!(e.message(), "expected `NAME`, pass `--help` for usage information");
        assert_eq!(e.command(), ["set-output"]);
    },
}

# fn main() {
// By hand; `.bin_name("playr")` makes usage lines read as `run` prints them.
let (_globals, invocation) = app().bin_name("playr").parse(cli! { set-output hdmi }).unwrap();
assert_eq!(invocation.path(), ["set-output"]);

let e = app().bin_name("playr").parse(cli! { set-output }).err().expect("a usage error");
assert_eq!(e.exit_code(), 2);
assert_eq!(
    e.unwrap_stderr(),
    "expected `NAME`, pass `--help` for usage information\n\nUsage: playr set-output NAME"
);
# }
```

- `app().run_with_args(cli! { .. }, mk_ctx)` runs everything and returns the exit code;
  `app().run_captured(cli! { .. }, mk_ctx)` runs the same and returns a `Captured`: `code()`,
  and what hicli printed, `stdout()` and `stderr()`, byte for byte as `run` prints to a pipe
  (`"Error: …\n"`, a `Failure::Usage` with its command's usage line), never coloured;
  `app().complete(cli! { sort "" })` returns what the shell would offer;
  `invocation.run(&ctx)` runs the selected command against a context you built.

### A command end to end against a fake backend

The context is yours (ADR-014): let it own the backend and the writer, and a test swaps
both. The command never calls `println!`, so its output is assertable in-process; hicli
prints only its own help and errors, and `run_captured` returns those.

```rust
# use hicli::{app, cli, command, App, Failure};
# use hicli::bpaf::pure;
# use std::{cell::RefCell, io::Write, rc::Rc};
/// What the tracks come from: a server in `main`, a fake in a test
pub trait Tracks { fn list(&self) -> Result<Vec<String>, String>; }

pub struct Ctx { tracks: Box<dyn Tracks>, out: RefCell<Box<dyn Write>> }

/// List the tracks, one a line
#[command]
fn ls(ctx: &Ctx) -> Result<(), Failure> {
    let mut out = ctx.out.borrow_mut();
    for track in ctx.tracks.list()? {
        writeln!(out, "{track}")?;
    }
    Ok(())
}

fn app() -> App<(), Ctx> { app! { globals: pure(()), commands: [ls] } }

/// A writer the test keeps a handle on
#[derive(Clone, Default)]
struct Shared(Rc<RefCell<Vec<u8>>>);
impl Write for Shared {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.0.borrow_mut().write(b) }
    fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}

struct TwoTracks;
impl Tracks for TwoTracks {
    fn list(&self) -> Result<Vec<String>, String> { Ok(vec!["a".into(), "b".into()]) }
}
struct Down;
impl Tracks for Down {
    fn list(&self) -> Result<Vec<String>, String> { Err("server unreachable".into()) }
}

fn ctx(tracks: impl Tracks + 'static, out: &Shared) -> Ctx {
    Ctx { tracks: Box::new(tracks), out: RefCell::new(Box::new(out.clone())) }
}

# fn main() {
let out = Shared::default();
let c = ctx(TwoTracks, &out);
assert_eq!(app().run_with_args(cli! { ls }, move |_| Ok(c)), 0);
assert_eq!(*out.0.borrow(), b"a\nb\n");

// What hicli prints for the failure: capture the run.
let c = ctx(Down, &Shared::default());
let run = app().run_captured(cli! { ls }, move |_| Ok(c));
assert_eq!(run.code(), 1);
assert_eq!(run.stderr(), "Error: server unreachable\n");
# }
```

In `main`, `out` is `RefCell::new(Box::new(std::io::stdout()))` and `tracks` the real client.

### An `env` option, without `set_var`

What a test of an `env = "VAR"` option needs is there with the variable unset: the value
typed as the flag reaches the command through the same `FromStr`, and `--help` shows the
wiring as `[env:VAR: N/A]`.

```rust
# use hicli::{app, cli, command, App, Arg};
# use hicli::bpaf::pure;
# use std::cell::RefCell;
/// The node to talk to
#[derive(Debug, Clone, PartialEq, Arg)]
#[arg(long = "node", metavar = "HOST", env = "HICLI_QUICKREF_NODE")]
pub struct Node(pub String);

#[derive(Default)]
pub struct Ctx { seen: RefCell<Option<Node>> }

/// Check that the node answers
#[command]
fn ping(node: Node, ctx: &Ctx) { *ctx.seen.borrow_mut() = Some(node); }

fn app() -> App<(), Ctx> { app! { globals: pure(()), commands: [ping] } }

# fn main() {
// The value: type the flag.
let (_, invocation) = app().parse(cli! { ping --node x }).unwrap();
let ctx = Ctx::default();
invocation.run(&ctx).unwrap();
assert_eq!(ctx.seen.take(), Some(Node("x".into())));

// The wiring: the help names the variable.
let help = app().run_captured(cli! { ping --help }, |_| Ok(Ctx::default()));
assert!(help.stdout().contains("[env:HICLI_QUICKREF_NODE: N/A]"), "{}", help.stdout());
# }
```

A test that needs the value read from the environment goes alone in its own test binary
(`tests/arg_env.rs` is one): the environment is process-global, so a `set_var` races every
other test in the binary, which is why edition 2024 makes `set_var` `unsafe`. hicli tests
its own precedence and `Option` semantics that way. An environment read in `mk_ctx` is the
consumer's: take a map through the context's own constructor (ADR-014).

## 11. Gotchas

1. **Constructor name clash.** `#[derive(Arg)]` writes a snake_case fn beside the type
   (`Filters` writes `filters()`). A `#[command] fn filters` in the same module is E0428,
   "the name `filters` is defined multiple times". Name types for what they carry
   (`FilterArgs`), not for a command.
2. **Positionals last**, in a command's parameters and a struct's fields. For types
   `#[derive(Arg)]` spelled or composed it is a compile error, at the one to move:

   ```text
   fn create(name: Name, force: Force, ctx: &Ctx) {}
   // error[E0080]: evaluation panicked: `force: Force` is an option, but it comes after
   // `name: Name`, which takes a positional: bpaf reads a command's options before its
   // positionals, so move `force` before `name`
   ```

   A hand-written or `#[derive(Bpaf)]` type claims nothing: a debug build panics the
   first time the app runs, a release build when `--help` renders. Flags can still go
   anywhere on the command line.

   ```compile_fail
   # use hicli::{command, Arg};
   # struct Ctx;
   /// The event's name
   #[derive(Debug, Clone, Arg)]
   #[arg(positional = "NAME")]
   pub struct Name(pub String);

   /// Overwrite an existing event
   #[derive(Debug, Clone, Arg)]
   #[arg(long, short = 'f')]
   pub struct Force(pub bool);

   /// create an event
   #[command]
   fn create(name: Name, force: Force, ctx: &Ctx) {}
   # fn main() {}
   ```
3. **`missing_docs` on composed structs.** A struct doc is a heading and a field doc an
   override, so an undocumented one is deliberate: `#[allow(missing_docs)]` on them. A
   command, group or spelled type with no doc comment is a compile error.
4. **`#[arg(..)]` goes on a type, never on a field or a parameter.** Parameters have no
   attributes. Spell the value on a newtype.
5. **`Option` of an already-optional type** is a compile error (section 5).
6. **When you still need `#[derive(Bpaf)]`:** a guard, `some` (one or more) or a fallback
   shown in help. Write `#[derive(Bpaf, Arg)]` with a `#[bpaf(..)]` attribute (without
   one the struct is composed, and E0428) and add `bpaf = "0.9"`. There the struct doc is
   a heading and a field doc is its row; no `# Arguments` or field-doc override.
7. **A bare name in `commands!` is a handle.** A local `Command` needs parentheses:
   `commands![(c)]`. External subcommands are allowlisted by absolute path, never `$PATH`.

## 12. clap to hicli

The code is about as long as clap's at a few commands, and shorter with each command after that.
The newtype per argument is the design, not ceremony. Parsing makes illegal states unrepresentable, so a command gets a `Port` rather than an unchecked `u16`. The type's help, completion and errors are written once.

The differences:
- MSRV 1.99.
- The help is bpaf's layout: the same content, but not byte-identical.
- Globals parse at the top level; a subtree's `global = true` is an options-only `#[group(args = Opts)]` (section 3).

Exit codes match clap's: `--help` exits 0 and usage errors exit 2.

| clap | hicli |
|---|---|
| `#[derive(Parser)]`, `enum Commands`, `match` | `app! { globals: .., commands: [..] }` |
| `#[derive(Subcommand)]` variant and its arm | `#[command] fn`; its doc comment is the help |
| nested subcommand enum | `#[group] mod`, inline or `pub mod x;` in a file |
| `about` / `long_about` / `after_help` | doc comment: first paragraph / the rest / `# Examples` |
| `#[arg(long)] name: String` | `#[arg(long, metavar = "NAME")] struct Name(String)` |
| positional; `bool` flag | `#[arg(positional = "NAME")]`; `struct Flag(bool)` with `#[arg(long)]` |
| `Option<T>` / `Vec<T>` | `Option<T>` parameter, or `T(Option<V>)` / `T(Vec<V>)` |
| `ValueEnum`; `value_parser` | `#[derive(Choice, Arg)]`; `FromStr` on the type |
| `env`; `alias`/`hide` | `env = ".."`; `#[command(alias = "..")]` / `hide` |
| `#[command(flatten)]`; `global = true` | composed `#[derive(Arg)]` struct; `globals:` |
| `global = true` on a subcommand's subtree | `#[group(args = Opts)]` + `#[command(curried)]` |
| per-arg help | the type's doc comment; `# Arguments` per command |
| `default_value` | no key: an `Option` defaulted in the body or `mk_ctx` |
| `version` / `about`; default subcommand | `.version(..)` / `.about(..)` on `App`; `#[command(default)]` |
| `clap_complete`; `get_matches_from` | `completion_script(shell, "bin")`; `App::parse(cli! { .. })` |
| `conflicts_with`, `requires`, `num_args` | not in hicli: `#[derive(Bpaf, Arg)]` |
