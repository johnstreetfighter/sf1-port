//! Prints the coverage ledger's summary for each original program.

use std::process::ExitCode;

fn main() -> ExitCode {
    match sf_ledger::Ledger::load(&sf_ledger::repo_root()) {
        Ok(ledger) => {
            print!("{}", ledger.summary());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("sf-ledger: {e}");
            ExitCode::FAILURE
        }
    }
}
