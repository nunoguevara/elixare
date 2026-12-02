use std::env;

use crate::languages;
use crate::miscellaneous;
use crate::status::Status;

pub fn run() -> Result<(), Status> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 || args[1] == "--help" || args[1] == "-h" {
        miscellaneous::help();
        return Ok(());
    }

    if args[1] == "--version" || args[1] == "-v" {
        miscellaneous::version();
        return Ok(());
    }

    if args[1] == "--lang" || args[1] == "-l" {
        miscellaneous::lang();
        return Ok(());
    }

    if args[1] == "--custom-lang" || args[1] == "-cl" {
        miscellaneous::custom_lang();
        return Ok(());
    }

    let language: &str = args.get(1).ok_or(Status::InsufficientArgs)?;
    let filename: &str = args.get(2).ok_or(Status::NoName)?;
    
    if filename == "-" {
        languages::write_stdout(&language)?;
        return Ok(());
    };

    languages::write_file(&filename, &language)?;
    return Ok(());
}
