//! What `#[derive(Arg)]`'s spelled mode expands into, and nothing else.
//!
//! `#[doc(hidden)]` and not part of the API: the paths here are named by
//! generated code only, and may change in any release.
//!
//! # The completer probe
//!
//! A spelled option over a [`Choice`] completes its names on its own, without
//! a `complete = …` key. The derive cannot ask whether a type is a `Choice` —
//! a proc macro sees tokens, not traits — so it asks the compiler, through
//! method resolution ("autoref specialisation"):
//!
//! ```ignore
//! use ::hicli::__private::{IsChoice as _, NotChoice as _};
//! let complete = (&::hicli::__private::Probe::<SortField>::NEW).completer();
//! let help = (&::hicli::__private::Probe::<SortField>::NEW).help_row(help);
//! ```
//!
//! The receiver is `&Probe<T>`. Method lookup tries the receiver's own type
//! first, where only [`IsChoice`] has a method (its `&self` *is*
//! `&Probe<T>`), and that impl applies only when `T: Choice`. Failing that,
//! lookup auto-references to `&&Probe<T>`, where [`NotChoice`]'s impl for
//! `&Probe<T>` always applies. The type must be concrete at the call, which it
//! is in every expansion. The same probe writes the help row: a choice's
//! names follow its help (ADR-018).
//!
//! # The parse probe
//!
//! A spelled one-value type `T(I)` parses a word through `T`'s own `FromStr`
//! when it has one, and through `I`'s — then wraps — when it does not
//! (ADR-018). The same autoref trick asks which:
//!
//! ```ignore
//! use ::hicli::__private::{SelfFromStr as _, FieldFromStr as _};
//! let v = (&::hicli::__private::FromStrOf::<LimitArg, NonZeroUsize>(LimitArg))
//!     .parse_word(w.as_str());
//! ```
//!
//! The receiver is `&FromStrOf<T, I>`. [`SelfFromStr`] is implemented for
//! `FromStrOf<T, I>` when `T: FromStr`, so its `&self` matches the receiver
//! as it is; failing that, lookup auto-references and finds [`FieldFromStr`],
//! implemented for `&FromStrOf<T, I>` when `I: FromStr`. Neither impl bounds
//! the `Err`, so a type whose `FromStr` exists is never skipped over in
//! silence; when neither applies the call is E0599, naming both bounds.
//! [`SelfFromOs`] / [`FieldFromOs`] are the same pair for a path value read
//! by bpaf as a `PathBuf` / `OsString`.
//!
//! # The remember probe
//!
//! A derived type records each value it parses, so a later completer can read
//! it through [`earlier`](crate::earlier) — but only a `Clone` type can be
//! recorded, and the derive cannot ask whether a type is `Clone`. The same
//! autoref trick asks:
//!
//! ```ignore
//! use ::hicli::__private::{Remembers as _, Forgets as _};
//! (&::hicli::__private::Probe::<Node>::NEW).remember(&value);
//! ```
//!
//! [`Remembers`] is implemented for `Probe<T>` when `T: Clone + 'static`, and
//! records a clone; failing that, lookup auto-references and finds
//! [`Forgets`], implemented for `&Probe<T>`, which does nothing.
//!
//! # The completer shapes
//!
//! A spelled type's `complete = f` is `fn(&str) -> Vec<Candidate>`, or
//! `fn(&str, Option<&D>) -> Vec<Candidate>` to read an earlier argument `D`.
//! [`Complete`] is implemented for both, told apart by its marker parameter,
//! so the derive writes one call, `Complete::complete(&f, word)`, for either.

use std::any::{Any, TypeId};
use std::cell::{Cell, RefCell};
use std::ffi::OsStr;
use std::fmt::{self, Display};
use std::marker::PhantomData;
use std::rc::Rc;
use std::str::FromStr;

use bpaf::doc::{Doc, Style};
use bpaf::parsers::NamedArg;
use bpaf::Parser;

use crate::arg::{earlier, Arg, Candidate};
use crate::choice::{complete_choice, Choice};

/// A value that only carries a type, for method resolution to look at.
pub struct Probe<T>(PhantomData<T>);

impl<T> Probe<T> {
    /// The probe for `T`.
    pub const NEW: Self = Probe(PhantomData);
}

/// What a probed type that is a [`Choice`] brings: its names, as completions
/// and at the end of its help row.
pub trait IsChoice {
    /// The completer for the probed type.
    fn completer(&self) -> fn(&str) -> Vec<Candidate>;
    /// The help row for the probed type: `help`, then its names.
    fn help_row(&self, help: &str) -> Doc;
}

impl<T: Choice> IsChoice for Probe<T> {
    fn completer(&self) -> fn(&str) -> Vec<Candidate> {
        complete_choice::<T>
    }
    fn help_row(&self, help: &str) -> Doc {
        choice_help::<T>(help)
    }
}

/// What every other probed type brings: nothing.
pub trait NotChoice {
    /// The completer for the probed type.
    fn completer(&self) -> fn(&str) -> Vec<Candidate>;
    /// The help row for the probed type: `help`, unchanged.
    fn help_row(&self, help: &str) -> Doc;
}

impl<T> NotChoice for &Probe<T> {
    fn completer(&self) -> fn(&str) -> Vec<Candidate> {
        no_candidates
    }
    fn help_row(&self, help: &str) -> Doc {
        Doc::from(help)
    }
}

/// The completer that offers nothing.
pub fn no_candidates(_: &str) -> Vec<Candidate> {
    Vec::new()
}

/// A choice's help row: `help`, then ` [a, b, c]` with each name a literal
/// (bold in colour); nothing is appended when `C` has no variants. A help
/// ending in a single full stop gets the list before it: `… precedence
/// [never].` — an ellipsis or other punctuation stays before the list.
pub fn choice_help<C: Choice>(help: &str) -> Doc {
    if C::VARIANTS.is_empty() {
        return Doc::from(help);
    }
    let (body, stop) = match help.strip_suffix('.') {
        Some(body) if !body.ends_with('.') => (body, "."),
        _ => (help, ""),
    };
    let mut doc = Doc::from(body);
    doc.text(" [");
    for (i, c) in C::VARIANTS.iter().enumerate() {
        if i > 0 {
            doc.text(", ");
        }
        doc.literal(c.name());
    }
    doc.text("]");
    doc.text(stop);
    doc
}

/// A self-spelled choice enum's whole chain: the head built around its help
/// row, completion with `C`'s names, and a parse whose error is
/// [`named`] by `name`.
///
/// One function with one `C: Choice` bound, so an enum spelled by `#[arg(…)]`
/// without `#[derive(Choice)]` is a single E0277 — the trait's own message and
/// note — rather than that plus a `FromStr` error listing the standard
/// library's implementors.
pub fn choice<C: Choice, P: Parser<String>>(
    name: &'static str,
    help: &str,
    head: impl FnOnce(Doc) -> P,
) -> impl Parser<C> {
    head(choice_help::<C>(help))
        .complete(|w: &String| complete_choice::<C>(w))
        .parse(move |w: String| w.parse::<C>().map_err(|e| named(name, e)))
}

/// Parses one word into `T`; `.0` wraps a parsed field into `T`.
///
/// The receiver of the parse probe: `(&FromStrOf::<T, I>(wrap)).parse_word(w)`
/// picks [`SelfFromStr`] when `T: FromStr`, else [`FieldFromStr`].
pub struct FromStrOf<T, I>(pub fn(I) -> T);

/// The parse of a type with its own `FromStr`: the type's rule wins.
pub trait SelfFromStr {
    /// What the word parses into.
    type Value;
    /// What a word that does not parse is.
    type Error;
    /// Parse `word` through the probed type's own `FromStr`.
    fn parse_word(&self, word: &str) -> Result<Self::Value, Self::Error>;
}

impl<T: FromStr, I> SelfFromStr for FromStrOf<T, I> {
    type Value = T;
    type Error = T::Err;
    fn parse_word(&self, word: &str) -> Result<T, T::Err> {
        word.parse()
    }
}

/// The parse of a type without a `FromStr`: its field's, then wrapped.
pub trait FieldFromStr {
    /// What the word parses into.
    type Value;
    /// What a word that does not parse is.
    type Error;
    /// Parse `word` through the field's `FromStr` and wrap it.
    fn parse_word(&self, word: &str) -> Result<Self::Value, Self::Error>;
}

impl<T, I: FromStr> FieldFromStr for &FromStrOf<T, I> {
    type Value = T;
    type Error = I::Err;
    fn parse_word(&self, word: &str) -> Result<T, I::Err> {
        word.parse::<I>().map(self.0)
    }
}

/// The parse of a path-valued type with its own `FromStr`: the type's rule,
/// on the path's UTF-8 text.
pub trait SelfFromOs {
    /// The word as bpaf read it: a `PathBuf` or an `OsString`.
    type Word;
    /// What the word parses into.
    type Value;
    /// What a word that does not parse is.
    type Error;
    /// Parse `word` through the probed type's own `FromStr`.
    fn parse_os(&self, word: Self::Word) -> Result<Self::Value, Self::Error>;
}

impl<T: FromStr, I: AsRef<OsStr>> SelfFromOs for FromStrOf<T, I> {
    type Word = I;
    type Value = T;
    type Error = OsWordError<T::Err>;
    fn parse_os(&self, word: I) -> Result<T, OsWordError<T::Err>> {
        word.as_ref()
            .to_str()
            .ok_or(OsWordError::NotUtf8)?
            .parse()
            .map_err(OsWordError::Parse)
    }
}

/// The parse of a path-valued type without a `FromStr`: the path unchanged,
/// wrapped — non-UTF-8 bytes kept.
pub trait FieldFromOs {
    /// The word as bpaf read it: a `PathBuf` or an `OsString`.
    type Word;
    /// What the word parses into.
    type Value;
    /// What a word that does not parse is: nothing.
    type Error;
    /// Wrap `word`.
    fn parse_os(&self, word: Self::Word) -> Result<Self::Value, Self::Error>;
}

impl<T, I> FieldFromOs for &FromStrOf<T, I> {
    type Word = I;
    type Value = T;
    type Error = std::convert::Infallible;
    fn parse_os(&self, word: I) -> Result<T, std::convert::Infallible> {
        Ok((self.0)(word))
    }
}

/// Why a path word did not parse through its type's own `FromStr`.
#[derive(Debug)]
pub enum OsWordError<E> {
    /// The word is not UTF-8, so no `FromStr` can see it.
    NotUtf8,
    /// The type's `FromStr` rejected it.
    Parse(E),
}

impl<E: Display> Display for OsWordError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotUtf8 => f.write_str("not valid UTF-8"),
            Self::Parse(e) => e.fmt(f),
        }
    }
}

/// The usage-line spelling of an option with both a long and a short name:
/// `--long=META`.
///
/// bpaf's usage shows `-s=M` for a both-named option; hicli shows the long
/// name (#45). Attached with `.custom_usage`, which only usage lines read —
/// the help row still shows both names.
pub fn long_usage(long: &'static str, metavar: &'static str) -> Doc {
    Doc::from(
        &[
            (format!("--{long}").as_str(), Style::Literal),
            ("=", Style::Text),
            (metavar, Style::Metavar),
        ][..],
    )
}

/// The usage-line spelling of a switch with both a long and a short name:
/// `[--long]`.
///
/// A spelled switch is never required, because `Option`/`Vec` of one is a
/// compile error, so the brackets that `.switch()`'s own meta would add are
/// written here: `.custom_usage` replaces that meta whole (#45).
pub fn switch_usage(long: &'static str) -> Doc {
    Doc::from(
        &[
            ("[", Style::Text),
            (format!("--{long}").as_str(), Style::Literal),
            ("]", Style::Text),
        ][..],
    )
}

/// A spelled parse error, prefixed with the argument's spelling (ADR-018):
/// `` `--limit`: must be at least 1 ``.
pub fn named(name: &'static str, error: impl Display) -> String {
    format!("`{name}`: {error}")
}

/// Where an option's value came from, for [`named_option`] to say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Typed on the command line.
    Typed,
    /// Typed, and empty: bpaf's message already echoes the option (#32).
    Empty,
    /// Read from this environment variable (ADR-019 §5).
    Env(&'static str),
}

/// Where `word`, an option's value, came from. An empty word is [`Source::Empty`],
/// checked first, so a typed `--x=` is never blamed on the variable. Otherwise
/// it is [`Source::Env`] when `word` is what `$env` holds. (If the typed word
/// equals the env value and both are invalid, this says "from $VAR" too —
/// harmless, the env value fails the same way.)
pub fn source(env: Option<&'static str>, word: &OsStr) -> Source {
    if word.is_empty() {
        return Source::Empty;
    }
    match env {
        Some(var) if std::env::var_os(var).as_deref() == Some(word) => Source::Env(var),
        _ => Source::Typed,
    }
}

/// An option's parse error, named by where its value came from:
/// `` `--addr`: … `` when typed; the bare error when the value is empty, as
/// bpaf's message already echoes the option (`` `--addr ""` ``, #32); and
/// `` `--addr` from `$PLAYR_NODE`: … `` from the environment. The value itself
/// is never echoed — the environment is where secrets live.
pub fn named_option(name: &'static str, source: Source, error: impl Display) -> String {
    match source {
        Source::Typed => named(name, error),
        Source::Empty => error.to_string(),
        Source::Env(var) => format!("`{name}` from `${var}`: {error}"),
    }
}

/// [`choice`] for an option: its error is named through [`source`] and
/// [`named_option`]. A positional uses [`choice`].
pub fn choice_option<C: Choice, P: Parser<String>>(
    name: &'static str,
    env: Option<&'static str>,
    help: &str,
    head: impl FnOnce(Doc) -> P,
) -> impl Parser<C> {
    head(choice_help::<C>(help))
        .complete(|w: &String| complete_choice::<C>(w))
        .parse(move |w: String| {
            let source = source(env, OsStr::new(&w));
            w.parse::<C>().map_err(|e| named_option(name, source, e))
        })
}

/// An option's `env = "VAR"`: `named.env(var)`, unless `$VAR` is exported
/// but empty — then `named` unchanged, so the variable counts as unset, as in
/// clap (#40, ADR-019 amendment). Decided when the parser is built: bpaf
/// offers no way to drop an empty value at parse time.
pub fn env(named: NamedArg, var: &'static str) -> NamedArg {
    match std::env::var_os(var) {
        Some(v) if v.is_empty() => named,
        _ => named.env(var),
    }
}

/// What a probed `Clone` type brings: its parsed value is recorded.
pub trait Remembers {
    /// The probed type.
    type Value;
    /// Record a clone of `value`, for a later completer's
    /// [`earlier`](crate::earlier).
    fn remember(&self, value: &Self::Value);
}

impl<T: Clone + 'static> Remembers for Probe<T> {
    type Value = T;
    fn remember(&self, value: &T) {
        record_seen(value.clone());
    }
}

/// What every other probed type brings: nothing is recorded, so
/// [`earlier`](crate::earlier) sees `None` for it.
pub trait Forgets {
    /// The probed type.
    type Value;
    /// Do nothing: a type that is not `Clone` cannot be recorded.
    fn remember(&self, value: &Self::Value);
}

impl<T> Forgets for &Probe<T> {
    type Value = T;
    fn remember(&self, _: &T) {}
}

/// A spelled type's `complete = f`: `fn(&str) -> Vec<Candidate>`, or
/// `fn(&str, Option<&D>) -> Vec<Candidate>` reading an earlier argument `D`.
///
/// `Marker` tells the two impls apart — `(M,)` and `(M, D)` — and is always
/// inferred: a function has one of the two shapes.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a completer: `complete = f` takes `fn(&str) -> Vec<Candidate>`, or `fn(&str, Option<&D>) -> Vec<Candidate>` to read an earlier argument `D`",
    label = "expected `fn(&str)` or `fn(&str, Option<&D>)` with `D: Arg + Clone`",
    note = "the first parameter is the word as typed so far, `&str` — never the parsed value",
    note = "the second, if any, is `Option<&D>` where `D` is an argument type — a type that implements `Arg`, not `String` or another primitive — and is `Clone`, so its value can be recorded when it parses",
    note = "a candidate is `(value, Option<description>)`, both the same `Into<String>` type, such as `String` or `&str`"
)]
pub trait Complete<Marker> {
    /// A candidate's value and description.
    type Item: Into<String>;
    /// The candidates for `word`, the word as typed so far.
    fn complete(&self, word: &str) -> Vec<(Self::Item, Option<Self::Item>)>;
}

impl<F, M> Complete<(M,)> for F
where
    F: Fn(&str) -> Vec<(M, Option<M>)>,
    M: Into<String>,
{
    type Item = M;
    fn complete(&self, word: &str) -> Vec<(M, Option<M>)> {
        self(word)
    }
}

impl<F, M, D> Complete<(M, D)> for F
where
    F: Fn(&str, Option<&D>) -> Vec<(M, Option<M>)>,
    M: Into<String>,
    D: Arg + Clone + 'static,
{
    type Item = M;
    fn complete(&self, word: &str) -> Vec<(M, Option<M>)> {
        earlier::<D, _>(|d| self(word, d))
    }
}

thread_local! {
    /// The value of each argument type parsed since the last [`forget_seen`],
    /// keyed by its type; the last write wins. Shared (`Rc`), so a reader
    /// clones it out and nothing is borrowed while a completer runs.
    static SEEN: RefCell<Vec<(TypeId, Rc<dyn Any>)>> = const { RefCell::new(Vec::new()) };

    /// How many top-level parsers are being evaluated, one inside the other:
    /// only the outermost starts with nothing recorded.
    static DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// Record `value` as the one of its type seen in this parse, replacing an
/// earlier one.
pub(crate) fn record_seen<T: 'static>(value: T) {
    let id = TypeId::of::<T>();
    let value: Rc<dyn Any> = Rc::new(value);
    let replaced = SEEN.with(|s| {
        let mut s = s.borrow_mut();
        match s.iter_mut().find(|(t, _)| *t == id) {
            Some(slot) => Some(std::mem::replace(&mut slot.1, value)),
            None => {
                s.push((id, value));
                None
            }
        }
    });
    // Dropped after the borrow ends: a value's `Drop` may read what was seen.
    drop(replaced);
}

/// Hand `f` the value of type `T` recorded since the last [`forget_seen`].
///
/// The value is cloned out (an `Rc`) before `f` runs, so `f` may parse —
/// another App's `complete` inside a completer — without a borrow conflict.
pub(crate) fn with_seen<T: 'static, R>(f: impl FnOnce(Option<&T>) -> R) -> R {
    let id = TypeId::of::<T>();
    let seen = SEEN.with(|s| {
        s.borrow()
            .iter()
            .find(|(t, _)| *t == id)
            .map(|(_, v)| Rc::clone(v))
    });
    f(seen.as_deref().and_then(|v| v.downcast_ref::<T>()))
}

/// Forget every recorded value, so a value is seen only by the parse that
/// recorded it and not kept alive after.
pub fn forget_seen() {
    // Taken out before it is dropped, so a value's `Drop` never runs with the
    // list borrowed.
    let seen = SEEN.with(|s| std::mem::take(&mut *s.borrow_mut()));
    drop(seen);
}

/// The head of a top-level parser's evaluation: the outermost one starts
/// with nothing recorded; one nested inside it (an App's parser mounted as a
/// command of another) keeps what the outer one recorded.
pub(crate) fn enter_parser() {
    let depth = DEPTH.with(|d| d.replace(d.get() + 1));
    if depth == 0 {
        forget_seen();
    }
}

/// The end of a top-level parser's evaluation, after [`enter_parser`].
pub(crate) fn leave_parser() {
    DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
}

/// One parse through an App's entry point (`parse`, `complete`, a run): it
/// starts with nothing recorded and forgets it all when dropped. One begun
/// while another is being evaluated — a completer calling another App's
/// `complete` — sets the outer one's values aside and gives them back, so
/// neither sees the other's. Restoring the depth on drop also heals it after
/// a panic mid-evaluation inside an App entry point; a raw
/// `into_parser().run_inner` that panics is not healed (see `into_parser`).
pub(crate) struct ParseScope {
    depth: usize,
    outer: Vec<(TypeId, Rc<dyn Any>)>,
}

impl ParseScope {
    /// Begin a parse.
    pub(crate) fn begin() -> Self {
        let depth = DEPTH.with(|d| d.replace(0));
        let outer = SEEN.with(|s| std::mem::take(&mut *s.borrow_mut()));
        if depth == 0 {
            // Nothing outer to give back: what a raw parser left is dropped.
            drop(outer);
            return ParseScope {
                depth,
                outer: Vec::new(),
            };
        }
        ParseScope { depth, outer }
    }
}

impl Drop for ParseScope {
    fn drop(&mut self) {
        let outer = std::mem::take(&mut self.outer);
        let ours = SEEN.with(|s| std::mem::replace(&mut *s.borrow_mut(), outer));
        DEPTH.with(|d| d.set(self.depth));
        drop(ours);
    }
}

thread_local! {
    /// The `missing` hints of every parser evaluated since the last
    /// [`clear_hints`], as `(item, hint)` pairs in recording order, without
    /// duplicates (ADR-021 §4).
    static HINTS: RefCell<Vec<(&'static str, &'static str)>> = const { RefCell::new(Vec::new()) };
}

/// A spelled type's `missing = "…"` (ADR-021 §4): `p`, recording
/// `(item, hint)` whenever bpaf evaluates it.
///
/// The hint is never a bpaf fallback — a fallback hides the other branches
/// of an alternation. The App reads what was recorded after the parse
/// ([`take_hints`]) and keeps a hint when bpaf's "expected …" sentence names
/// its `item`. In an alternation bpaf evaluates every branch, so each
/// branch's marker runs. A parser run outside an App records into a list no
/// one reads: the hint belongs to the App.
pub fn missing<T, P: Parser<T>>(p: P, item: &'static str, hint: &'static str) -> impl Parser<T> {
    let mark = bpaf::pure(()).map(move |()| record(item, hint));
    let value = p;
    bpaf::construct!(mark, value).map(|((), v)| v)
}

/// Record `(item, hint)`, once.
fn record(item: &'static str, hint: &'static str) {
    HINTS.with(|h| {
        let mut h = h.borrow_mut();
        if !h.contains(&(item, hint)) {
            h.push((item, hint));
        }
    });
}

/// Forget every recorded hint: called before a parse, so what
/// [`take_hints`] returns after it is that parse's alone.
pub(crate) fn clear_hints() {
    HINTS.with(|h| h.borrow_mut().clear());
}

/// The hints recorded since [`clear_hints`], in recording order, leaving none.
pub(crate) fn take_hints() -> Vec<(&'static str, &'static str)> {
    HINTS.with(|h| std::mem::take(&mut *h.borrow_mut()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[allow(unused_imports)]
    use super::{FieldFromOs as _, FieldFromStr as _, SelfFromOs as _, SelfFromStr as _};
    #[allow(unused_imports)]
    use super::{IsChoice as _, NotChoice as _};
    use crate::Shell;
    use std::path::PathBuf;

    /// A path that must name an existing file: its own `FromStr` says so.
    #[derive(Debug)]
    struct Existing(PathBuf);

    impl FromStr for Existing {
        type Err = String;
        fn from_str(s: &str) -> Result<Self, String> {
            let p = PathBuf::from(s);
            if p.is_file() {
                Ok(Existing(p))
            } else {
                Err("does not exist".to_string())
            }
        }
    }

    /// A title: no `FromStr` of its own.
    #[derive(Debug, PartialEq)]
    struct Title(String);

    /// A path: no `FromStr` of its own.
    #[derive(Debug, PartialEq)]
    struct Out(PathBuf);

    // The borrow is the mechanism under test, as for `Probe`.
    #[allow(clippy::needless_borrow)]
    #[test]
    fn the_parse_probe_picks_the_type_when_both_apply() {
        let e = (&FromStrOf::<Existing, PathBuf>(Existing)).parse_word("no/such");
        assert_eq!(e.expect_err("not a file"), "does not exist");
        let ok = (&FromStrOf::<Existing, PathBuf>(Existing)).parse_word("Cargo.toml");
        assert_eq!(ok.expect("a file").0, PathBuf::from("Cargo.toml"));
    }

    #[allow(clippy::needless_borrow)]
    #[test]
    fn the_parse_probe_picks_the_field_when_the_type_has_no_from_str() {
        let t = (&FromStrOf::<Title, String>(Title)).parse_word("x");
        assert_eq!(t, Ok(Title("x".to_string())));
    }

    #[allow(clippy::needless_borrow)]
    #[test]
    fn the_os_probe_picks_the_type_and_keeps_bytes_for_the_field() {
        let ok = (&FromStrOf::<Existing, PathBuf>(Existing)).parse_os(PathBuf::from("Cargo.toml"));
        assert!(ok.is_ok());
        let e = (&FromStrOf::<Existing, PathBuf>(Existing)).parse_os(PathBuf::from("no/such"));
        assert_eq!(e.expect_err("not a file").to_string(), "does not exist");
        let out = (&FromStrOf::<Out, PathBuf>(Out)).parse_os(PathBuf::from("x"));
        assert_eq!(out, Ok(Out(PathBuf::from("x"))));
    }

    #[cfg(unix)]
    #[allow(clippy::needless_borrow)]
    #[test]
    fn a_non_utf8_path_is_an_error_for_the_type_and_kept_for_the_field() {
        use std::os::unix::ffi::OsStrExt;
        let raw = PathBuf::from(OsStr::from_bytes(b"caf\xe9"));
        let e = (&FromStrOf::<Existing, PathBuf>(Existing)).parse_os(raw.clone());
        assert!(matches!(e, Err(OsWordError::NotUtf8)), "{e:?}");
        assert_eq!(e.expect_err("not UTF-8").to_string(), "not valid UTF-8");
        let out = (&FromStrOf::<Out, PathBuf>(Out)).parse_os(raw.clone());
        assert_eq!(out.expect("kept").0.as_os_str().as_bytes(), b"caf\xe9");
    }

    // The borrow is the mechanism under test: the generated code writes
    // `(&Probe::<T>::NEW).completer()`, and so must the test.
    #[allow(clippy::needless_borrow)]
    #[test]
    fn the_probe_picks_the_choice_completer_for_a_choice() {
        let complete = (&Probe::<Shell>::NEW).completer();
        assert_eq!(
            complete("").into_iter().map(|(n, _)| n).collect::<Vec<_>>(),
            ["bash", "zsh", "fish"]
        );
        assert_eq!(complete("z").len(), 1);
    }

    #[test]
    fn the_probe_picks_no_candidates_for_anything_else() {
        // Here the borrow is needed: `NotChoice` is implemented for
        // `&Probe<T>`, and the lookup reaches it by auto-referencing that.
        let complete = (&Probe::<String>::NEW).completer();
        assert!(complete("").is_empty());
        let complete = (&Probe::<u16>::NEW).completer();
        assert!(complete("8").is_empty());
        let complete = (&Probe::<std::path::PathBuf>::NEW).completer();
        assert!(complete("").is_empty());
    }

    #[allow(clippy::needless_borrow)]
    #[test]
    fn the_probe_writes_a_choice_help_row_with_its_names() {
        assert_eq!(
            (&Probe::<Shell>::NEW).help_row("x").monochrome(true),
            "x [bash, zsh, fish]"
        );
        assert_eq!((&Probe::<String>::NEW).help_row("x").monochrome(true), "x");
    }

    /// A choice with nothing to choose from.
    #[derive(Debug)]
    enum Nothing {}

    impl Choice for Nothing {
        const VARIANTS: &'static [Self] = &[];
        fn name(&self) -> &'static str {
            match *self {}
        }
        fn description(&self) -> Option<&'static str> {
            match *self {}
        }
    }

    impl FromStr for Nothing {
        type Err = crate::UnknownChoice;
        fn from_str(s: &str) -> Result<Self, Self::Err> {
            Err(crate::UnknownChoice::new::<Self>(s))
        }
    }

    impl Display for Nothing {
        fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
            match *self {}
        }
    }

    #[test]
    fn the_names_go_before_a_final_full_stop() {
        assert_eq!(
            choice_help::<Shell>("Never played takes precedence.").monochrome(true),
            "Never played takes precedence [bash, zsh, fish]."
        );
    }

    #[test]
    fn the_names_go_after_an_ellipsis_or_other_punctuation() {
        assert_eq!(
            choice_help::<Shell>("And more...").monochrome(true),
            "And more... [bash, zsh, fish]"
        );
        assert_eq!(
            choice_help::<Shell>("Which one?").monochrome(true),
            "Which one? [bash, zsh, fish]"
        );
        assert_eq!(
            choice_help::<Shell>("The shell").monochrome(true),
            "The shell [bash, zsh, fish]"
        );
    }

    #[test]
    fn a_choice_without_variants_gets_no_suffix() {
        assert_eq!(choice_help::<Nothing>("x").monochrome(true), "x");
    }

    #[test]
    fn named_option_says_where_the_value_came_from_and_never_echoes_it() {
        assert_eq!(
            named_option("--addr", Source::Env("ADDR"), "invalid"),
            "`--addr` from `$ADDR`: invalid"
        );
        assert_eq!(
            named_option("--addr", Source::Typed, "invalid"),
            "`--addr`: invalid"
        );
        // bpaf's message already echoes the option for an empty value.
        assert_eq!(named_option("--addr", Source::Empty, "invalid"), "invalid");
    }

    #[test]
    fn source_tells_typed_empty_and_env_apart() {
        // A variable no test sets is never the source.
        assert_eq!(
            source(Some("HICLI_PRIVATE_TEST_NEVER_SET"), OsStr::new("x")),
            Source::Typed
        );
        assert_eq!(source(None, OsStr::new("x")), Source::Typed);
        assert_eq!(source(None, OsStr::new("")), Source::Empty);
        assert_eq!(
            source(Some("HICLI_PRIVATE_TEST_NEVER_SET"), OsStr::new("")),
            Source::Empty
        );
        // `Env`, and `Empty` with the variable exported empty, need the
        // environment changed: that is `tests/arg_env.rs` and
        // `tests/arg_env_empty.rs`, each the only test in its binary — here
        // other tests run on other threads.
    }

    #[test]
    fn named_prefixes_the_spelling() {
        assert_eq!(
            named("--limit", "must be at least 1"),
            "`--limit`: must be at least 1"
        );
    }

    #[test]
    fn choice_names_the_argument_in_its_error() {
        let e = choice::<Shell, _>("SHELL", "s", |h| {
            bpaf::positional::<String>("SHELL").help(h)
        })
        .to_options()
        .run_inner(&["tcsh"][..])
        .expect_err("not a shell")
        .unwrap_stderr();
        assert_eq!(
            e,
            "couldn't parse `tcsh`: `SHELL`: expected `bash`, `zsh` or `fish`"
        );
        let ok = choice::<Shell, _>("SHELL", "s", |h| {
            bpaf::positional::<String>("SHELL").help(h)
        })
        .to_options()
        .run_inner(&["zsh"][..])
        .expect("a shell");
        assert_eq!(ok, Shell::Zsh);
    }

    #[test]
    fn missing_records_its_hint_once_whenever_it_is_evaluated() {
        clear_hints();
        let p = || missing(bpaf::positional::<String>("HASH"), "HASH", "give a hash");
        // Absent: recorded, and bpaf's own message is untouched.
        let e = p()
            .to_options()
            .run_inner(&[] as &[&str])
            .expect_err("missing")
            .unwrap_stderr();
        assert_eq!(e, "expected `HASH`, pass `--help` for usage information");
        // Present: recorded too — the App filters by bpaf's message.
        let v = p().to_options().run_inner(&["x"][..]).expect("parses");
        assert_eq!(v, "x");
        assert_eq!(take_hints(), [("HASH", "give a hash")]);
        assert!(take_hints().is_empty());
    }

    /// A node: an argument type that can be recorded.
    #[derive(Debug, Clone, PartialEq)]
    struct Node(String);

    impl Arg for Node {
        fn parser() -> impl Parser<Self> {
            bpaf::long("node").argument::<String>("NODE").map(Node)
        }
    }

    /// An argument type that is not `Clone`, so it is never recorded.
    struct Secret;

    impl Arg for Secret {
        fn parser() -> impl Parser<Self> {
            bpaf::pure(()).map(|()| Secret)
        }
    }

    fn seen_node() -> Option<Node> {
        earlier(|n: Option<&Node>| n.cloned())
    }

    #[test]
    fn the_last_value_recorded_wins_until_forgotten() {
        forget_seen();
        assert_eq!(seen_node(), None);
        record_seen(Node("a".into()));
        record_seen(Node("b".into()));
        assert_eq!(seen_node(), Some(Node("b".into())));
        forget_seen();
        assert_eq!(seen_node(), None);
    }

    // The borrow is the mechanism under test, as for the choice probe.
    #[allow(clippy::needless_borrow)]
    #[test]
    fn the_remember_probe_records_a_clone_and_forgets_anything_else() {
        #[allow(unused_imports)]
        use super::{Forgets as _, Remembers as _};
        forget_seen();
        (&Probe::<Node>::NEW).remember(&Node("x".into()));
        assert_eq!(seen_node(), Some(Node("x".into())));
        (&Probe::<Secret>::NEW).remember(&Secret);
        assert!(earlier(|s: Option<&Secret>| s.is_none()));
        forget_seen();
    }

    /// The candidates `c` offers for `word`, values only.
    fn offered<M>(c: &impl Complete<M>, word: &str) -> Vec<String> {
        c.complete(word)
            .into_iter()
            .map(|(v, _)| v.into())
            .collect()
    }

    fn by_word(word: &str) -> Vec<Candidate> {
        vec![(format!("{word}!"), None)]
    }

    fn by_node(word: &str, node: Option<&Node>) -> Vec<(&'static str, Option<&'static str>)> {
        match (word, node) {
            ("", Some(n)) if n.0 == "prod" => vec![("prod-job", Some("on prod"))],
            _ => vec![("none", None)],
        }
    }

    #[test]
    fn a_completer_of_the_word_alone_is_handed_the_word() {
        assert_eq!(offered(&by_word, "ab"), ["ab!"]);
    }

    #[test]
    fn a_completer_of_an_earlier_argument_is_handed_what_was_recorded() {
        forget_seen();
        assert_eq!(offered(&by_node, ""), ["none"]);
        record_seen(Node("prod".into()));
        assert_eq!(offered(&by_node, ""), ["prod-job"]);
        forget_seen();
    }

    #[test]
    fn clear_hints_forgets_what_was_recorded() {
        record("A", "a");
        record("B", "b");
        record("A", "a");
        clear_hints();
        assert!(take_hints().is_empty());
        record("B", "b");
        record("A", "a");
        record("B", "b");
        assert_eq!(take_hints(), [("B", "b"), ("A", "a")]);
    }
}
