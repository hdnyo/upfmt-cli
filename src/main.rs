use std::env;
use std::io::{self, BufRead, BufReader};
use std::process::ExitCode;

use upfmt::{format_uptime, parse_seconds};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let first = match args.next() {
        Some(value) => value,
        None => {
            print_usage();
            return ExitCode::from(2);
        }
    };

    if first == "--stdin" || first == "-" {
        if args.next().is_some() {
            eprintln!("error: --stdin does not take extra arguments");
            return ExitCode::from(2);
        }
        return read_stdin();
    }

    if args.next().is_some() {
        eprintln!("error: expected exactly one seconds value");
        return ExitCode::from(2);
    }

    match parse_seconds(&first) {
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

fn print_usage() {
    eprintln!("usage: upfmt <seconds>");
    eprintln!("       upfmt --stdin");
}

fn read_stdin() -> ExitCode {
    let stdin = io::stdin();
    let reader = BufReader::new(stdin.lock());
    let mut had_error = false;

    for (index, line) in reader.lines().enumerate() {
        let line = match line {
            Ok(value) => value,
            Err(err) => {
                eprintln!("input error: {err}");
                return ExitCode::from(1);
            }
        };
        if line.trim().is_empty() {
            continue;
        }
        match parse_seconds(&line) {
            Ok(seconds) => println!("{}", format_uptime(seconds)),
            Err(err) => {
                eprintln!("line {}: {err}", index + 1);
                had_error = true;
            }
        }
    }

    if had_error {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
