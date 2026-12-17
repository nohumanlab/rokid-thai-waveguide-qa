#![forbid(unsafe_code)]

use std::env;
use std::process;
use thai_waveguide_qa::{dispatch_core_cli, CORE_CLI_USAGE};

fn print_usage() {
    eprintln!(
        "{CORE_CLI_USAGE}\nEXIT CODES: 0 = pass, 1 = QA/runtime failure, 2 = invalid CLI usage"
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Some(code) = dispatch_core_cli(&args, None) {
        process::exit(code);
    }
    print_usage();
    process::exit(2);
}
