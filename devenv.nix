{ pkgs, inputs, ... }:
{
  # hicli — CLI-enable your code. A crates.io-publishable framework for building
  # modular CLIs: one subcommand is a documented function (`#[command]`), a group
  # of subcommands is a documented module whose children are discovered
  # (`#[group]`, on an inline or file module), and an argument is a type (`#[derive(Arg)]`) —
  # composed with `commands!`/`app!` into a command tree instead of a
  # hand-written dispatch match. Built on `bpaf` (parser-as-value combinators),
  # which hicli re-exports.
  #
  # Claude Code's agents, skills and settings are plain files under `.claude/`,
  # committed; nothing here generates them.

  # Stable toolchain only — hicli targets crates.io and stable-Rust
  # consumers (mdma-cli, ctx). No nightly features.
  languages.rust = {
    enable = true;
    channel = "stable";
    version = "1.99.0";
    components = [ "rustc" "cargo" "clippy" "rustfmt" "rust-analyzer" ];
  };

  # What a session runs: git and git-flow for branches, `just` for the
  # recipes, and Claude Code itself.
  packages = with pkgs; [
    git
    gitflow
    just
    inputs.claude-code-nix.packages.${pkgs.stdenv.hostPlatform.system}.default
  ];

  # Ludwig as it was last built in its own repo, until it is a package of its own.
  scripts.ludwig.exec = ''
    exec "$HOME/projects/ludwig/target/debug/ludwig" "$@"
  '';
}
