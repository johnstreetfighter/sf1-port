//! The `sf-romset` command reports a refused set by naming the file at fault.

use std::process::Command;

fn sf_romset() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sf-romset"))
}

#[test]
fn a_missing_folder_is_reported_with_exit_code_1() {
    let missing = std::env::temp_dir().join("sf-romset-cli-no-such-folder");
    let out = sf_romset().arg(&missing).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("not the sf set: the folder does not exist"),
        "{stderr}"
    );
}

#[test]
fn an_empty_folder_names_the_first_missing_file() {
    let folder = std::env::temp_dir().join(format!("sf-romset-cli-empty-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let out = sf_romset().arg(&folder).output().unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(out.status.code(), Some(1));
    let first = &sf_romset::file_names()[0];
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains(&format!("{first} is missing")), "{stderr}");
}

#[test]
fn no_path_is_a_usage_error() {
    let out = sf_romset().output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}
