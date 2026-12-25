//! sf-romset: check a ROM set against the reference version.
//!
//! Usage: `sf-romset <folder | .zip | .7z>`. Exit 0 when the set matches,
//! 1 when it does not (the message names the first file at fault), 2 on a
//! usage error.

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        eprintln!("usage: sf-romset <folder | .zip | .7z>");
        return ExitCode::from(2);
    };
    let path = PathBuf::from(path);
    let (set, description) = sf_romset::set_name();
    match sf_romset::load(&path) {
        Ok(verified) => {
            println!(
                "{}: {} files match {set} ({description})",
                path.display(),
                verified.files
            );
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{}: not the {set} set: {problem}", path.display());
            ExitCode::from(1)
        }
    }
}
