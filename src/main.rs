#![forbid(unsafe_code)]
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "--version") {
        println!("Usage: logname\n\nPrint the login name of the current user.\n\n      --help        display this help and exit\n      --version     output version information and exit");
        return ExitCode::SUCCESS;
    }
    if !args.is_empty() {
        eprintln!("logname: extra operand '{}'", args[0]);
        eprintln!("Try 'logname --help' for more information.");
        return ExitCode::from(1);
    }
    match sigmaos_logname::logname() {
        Ok(n) => {
            println!("{n}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("logname: {e}");
            ExitCode::from(1)
        }
    }
}
