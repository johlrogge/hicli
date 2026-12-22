//! The bpaf contract for an env option whose variable is set (ADR-019 §5,
//! #7): the help line bpaf renders, `[env:VAR = "v"]`. Plain bpaf through the
//! `hicli::bpaf` re-export, as in `tests/bpaf_contract.rs`, whose V-S1 pins
//! the unset form. **Re-run it on every bpaf upgrade.**
//!
//! The variable is set by the one test in this binary, so nothing else in the
//! process reads the environment while it changes.

use hicli::bpaf::{long, Parser};

#[test]
fn v_s1_a_set_env_option_shows_its_value_in_help() {
    const VAR: &str = "HICLI_BPAF_CONTRACT_ENV_SET";
    let help = || {
        long("node")
            .env(VAR)
            .help("the node")
            .argument::<String>("HOST")
            .to_options()
            .run_inner(&["--help"][..])
            .expect_err("--help is not a parse")
            .unwrap_stdout()
    };

    // Edition 2021: `set_var` is a safe function, and this crate forbids
    // `unsafe`. Sound here because this is the only test in its binary, so no
    // other thread reads or writes the environment meanwhile.
    std::env::set_var(VAR, "v");
    let set = help();
    std::env::remove_var(VAR);
    assert_eq!(
        set,
        "Usage: --node=HOST\n\n\
         Available options:\n        \
         --node=HOST  the node\n                     \
         [env:HICLI_BPAF_CONTRACT_ENV_SET = \"v\"]\n    \
         -h, --help       Prints help information\n"
    );
}
