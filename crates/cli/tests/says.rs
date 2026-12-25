//! What the commands print

use std::path::PathBuf;
use std::process::Command;

fn greenhorn(words: &[&str]) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = Command::new(env!("CARGO_BIN_EXE_greenhorn")).args(words).current_dir(root).output().expect("runs");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).expect("is text")
}

#[test]
fn the_law_of_the_smallest_pilot_is_as_the_readme_tells() {
    let said = greenhorn(&["law", "pilots/2.txt", "--flights", "1000"]);
    assert!(said.contains("It wants to fall at 1.6"), "{said}");
    assert!(said.contains("and, within 64 m, to drift so fast that home is always 6.2 s away."), "{said}");
    assert!(said.contains("No neuron is at its limit in 88 % of all decisions"), "{said}");
}

#[test]
fn each_pilot_of_a_folder_is_named() {
    let said = greenhorn(&["exam", "pilots", "--flights", "10"]);
    for name in ["2", "8", "8-hard", "24"] {
        assert!(said.lines().any(|l| l.starts_with(&format!("pilots/{name}.txt: "))), "{name} is not in:\n{said}");
    }
}
