# Feature & Release Workflow

hicli uses git flow. The coordinator (the main session) runs the git flow
commands itself; the `product-owner`, `architect`, `minion` and `reviewer`
agents in `.claude/agents/` (copied unchanged from Ludwig's templates) do the
scoping, design, building and review (`CLAUDE.md`, "Coordinator").

## Branch Model

- `master` — released code only, always tagged
- `develop` — integration branch, features merge here
- `feature/*` — individual features, branch from develop
- `release/*` — release prep, branch from develop
- `hotfix/*` — urgent fixes, branch from master

## Versioning (semver)

`hicli` is a crates.io library — semver compatibility is a hard external contract,
not just a convention:

- `feat` commits → minor bump (0.4.0 → 0.5.0)
- `fix` / `chore` commits → patch bump (0.5.0 → 0.5.1)
- Breaking change (`!`) → major bump (0.5.0 → 1.0.0)

Before `1.0.0`, minor bumps (`0.x.0`) may still carry breaking changes per Cargo's
pre-1.0 semver convention — but mark them `!` regardless, so the commit history stays
honest.

## Two crates, one version

The workspace publishes **two** crates, and they move as one:

- `hicli-macros` — the proc macros `#[command]`, `#[group]`,
  `commands!` and `#[derive(Arg)]`, re-exported as `hicli::command`,
  `hicli::group`, `hicli::commands` and `hicli::Arg`
- `hicli` — the runtime crate, which depends on it as
  `hicli-macros = { version = "=X.Y.Z", path = "macros" }`

Rules:

1. **The pin is exact (`=`).** `#[command]` expands into hicli's expansion shape,
   which is private by contract, so a mismatched pair is a broken pair.
2. **Bump both `Cargo.toml`s in the same commit** — `macros/Cargo.toml`'s
   `[package] version` and the root `Cargo.toml`'s `hicli-macros = { version = "=X.Y.Z" }`
   — so the two versions are never observed apart.
3. **Publish `hicli-macros` first.** `hicli` cannot be packaged until its exact
   pin resolves against the crates.io index. `just publish-dry` runs
   `cargo publish --dry-run --workspace`, which orders the two correctly and verifies
   `hicli` against the *locally* packaged macro crate. The real publish is two
   runs, macros first: `cargo publish -p hicli-macros`, wait until crates.io's index
   has it, then `cargo publish -p hicli`. **A plain `cargo publish` in the root
   publishes only `hicli`, which fails while `hicli-macros` X.Y.Z is not on the
   index yet** (it did for 0.10.0; nothing was uploaded).
4. **Name-check both crates before the first release.** `hicli` *and*
   `hicli-macros` must be free on crates.io — a taken macro-crate name blocks the
   release just as hard as a taken runtime-crate name. Check both at
   <https://crates.io/crates/hicli> and <https://crates.io/crates/hicli-macros>
   (ADR-007 renamed both),
   and confirm neither is a squatted placeholder.

## MSRV

`rust-version = "1.99"`, set in **both** `Cargo.toml` and `macros/Cargo.toml`.

1.99 is where attribute macros on file-module declarations stopped being
feature-gated, which is what `#[group] pub mod x;` needs (ADR-010).
`proc_macro::Span::local_file` (stable since 1.88) is still how `#[group]` finds the
declaring file. Older toolchains are not supported, so the number is a real floor and
not a hope.

Rules:

1. **Both manifests carry it, and they are bumped together**, in the same commit, for
   the same reason the versions are: the two crates are one artefact, and a macro crate
   that needs a newer compiler than its runtime crate admits to is a broken pair.
2. **Raising it is a breaking change for semver purposes** — mark the commit `!` and
   say which feature bought the bump.
3. **Say it once more in `README.md`** ("Rules and papercuts"), which is the only place
   a consumer reads before adding the dependency.

## Feature Workflow

1. **product-owner** scopes the slice against `VISION.md` and `ROADMAP.md`; the
   operator OKs the plan before it is built.
2. **architect** designs it against `docs/PLAN.md` and the ADRs, and splits it into
   briefs. If the feature must deviate from `docs/PLAN.md`, that document is updated
   first; a costly choice gets an ADR in `docs/adr/`, written by hand.
3. The coordinator starts the branch: `git flow feature start <name>`.
4. **minion**s build the briefs, each in its own worktree on a branch of its own off
   the feature branch (`feature/<name>-<part>`, named in the brief), test first, and
   commit their own work once `just check`, `just test` and `just lint` pass. The
   coordinator merges each into `feature/<name>`.
5. **reviewer** reads `git diff develop...feature/<name>`; fixes go back to a minion
   until the verdict is merge.
6. The coordinator runs `just ci` and finishes the branch:
   `git flow feature finish <name>`, then removes merged worktrees.

## Release Checklist

To cut a release, tell the coordinator: *"Release 0.x.0: follow RELEASING.md's
release checklist, stop before the push, and show me the result."*

1. **reviewer** — review everything since the last tag
   (`git diff v<last>...develop`).

2. **product-owner** — confirm the release delivers what `ROADMAP.md` promised.

3. `git flow release start 0.x.0`.

4. **documenter** — update README.md, QUICKREF.md, CHANGELOG.md, docs/PLAN.md **and the
   promo site (`site/`)** on the release branch. The site deploys from `master`, so it
   goes live with the release; its checklist is in the documenter skill
   (`.claude/skills/documenter/SKILL.md`).

5. Verify crates.io readiness:
   - `just ci` is green
   - `just publish-dry` succeeds — both crates, in order (see "Two crates, one
     version")
   - `Cargo.toml` metadata (`description`, `license`, `repository`, `readme`,
     `keywords`, `categories`) is complete **in both** `Cargo.toml` and
     `macros/Cargo.toml`
   - the exact pin in the root `Cargo.toml` matches `macros/Cargo.toml`'s version
   - `rust-version` is the same in both manifests and matches what `README.md` says
   - `examples/` CLI runs and demonstrates the current API (`just demo --help`)

6. `git flow release finish 0.x.0` — after the operator's OK.

7. **Operator** — push to remote and publish
   ```
   git push origin master develop
   git push origin v0.x.0
   cargo publish -p hicli-macros  # first; wait until crates.io's index has it
   cargo publish -p hicli         # never a plain `cargo publish` in the root
   ```

## Hotfix Checklist

1. `git flow hotfix start 0.x.y`
2. A **minion** commits the fix with its test; **reviewer** reads it.
3. `git flow hotfix finish 0.x.y` — after the operator's OK.
4. **Operator** — push and, if the hotfix affects a published version, publish a patch
   release to crates.io.

## Notes

- Agents never push or publish to crates.io: `.claude/settings.json` denies
  `git push`, and the push and the publish stay with the operator.
- Commits follow `.claude/skills/conventional-commits/SKILL.md`.
- `hicli` is a plain two-member cargo workspace (`.` and `macros`), published as two
  crates in one step.
