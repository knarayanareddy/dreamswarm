#![no_main]
//! Fuzz the bash security validator chain.
//! Run from `fuzz/` with `cargo +nightly fuzz run fuzz_bash_security`.

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(cmd) = std::str::from_utf8(data) {
        // Feed arbitrary command strings through the bash validator.
        // This exercises the blocklist patterns to find panics or
        // unexpected allow/deny decisions.
        let verdict = dreamswarm::tools::bash_tool::validate_command(cmd);
        let _ = format!("{verdict:?}");
    }
});
