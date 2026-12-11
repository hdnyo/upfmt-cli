use std::env;
use std::process::ExitCode;

use upfmt::{format_uptime, parse_seconds};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let value = match args.next() {
        Some(value) => value,
        None => {
            eprintln!("usage: upfmt <seconds>");
            return ExitCode::from(2);
        }
    };
    if args.next().is_some() {
        eprintln!("error: expected exactly one seconds value");
        return ExitCode::from(2);
    }
    match parse_seconds(&value) {
        Ok(seconds) => {
            println!("{}", format_uptime(seconds));
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(1)
        }
    }
}
