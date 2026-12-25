//! The lander here has to be the one in C, to the last bit.

use lander::{Brain, Flight};
use std::path::Path;
use std::process::Command;

fn compare(program: &Path, brain: Option<Vec<i8>>) {
    let weights = brain.iter().flatten().map(i8::to_string);
    let output = Command::new(program).args(["1", "150"]).args(weights).output().expect("runs");
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).expect("is text");
    assert_eq!(text.lines().count(), 150);
    for line in text.lines() {
        let seed = line.split(' ').next().and_then(|s| s.parse().ok()).expect("a seed");
        let mut flight = Flight::new(seed, brain.clone().map(Brain::new).into_iter().collect());
        let outcome = flight.finish(&[]);
        let c = &flight.craft;
        assert_eq!(line, format!("{seed} {} {} {} {} {} {} {}", outcome as i32, c.steps, c.x, c.y, c.vx, c.vy, c.tilt));
    }
}

#[test]
fn rust_and_c_fly_the_same_landings() {
    let c = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../c");
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join("fly");
    let sources = ["fly.c", "brain.c", "escapement/craft.c", "escapement/control.c"].map(|f| c.join(f));
    let built = Command::new("cc").args(["-O2", "-std=c11", "-Wall", "-Wextra", "-Werror", "-o"]).arg(&program).args(sources).status();
    assert!(built.expect("there is a C compiler").success());
    compare(&program, None);
    // Three brains that know nothing, but do something
    for seed in 1..4_u32 {
        let mut x = seed.wrapping_mul(2_654_435_769);
        let weights = (0..66).map(|_| (lander::fixed::random_bits(&mut x) >> 24) as i8).collect();
        compare(&program, Some(weights));
    }
    // Two that miss by a little, and one that aims 20 m to the side: what is still a landing has to be the same, too.
    let pilot = std::fs::read_to_string(c.join("../pilots/8.txt")).expect("a pilot");
    let words = pilot.lines().filter(|l| !l.starts_with('#')).flat_map(str::split_whitespace);
    let good: Vec<i8> = words.map(|w| w.parse().expect("a weight")).collect();
    for bit in [494, 507] {
        compare(&program, Some(Brain::new(good.clone()).flipped(bit).weights));
    }
    let mut aside = vec![0; 66];
    aside[..12].copy_from_slice(&[0, 0, -49, -61, 0, 4, -34, -52, 0, 0, 0, 21]);
    (aside[48], aside[58]) = (64, 64);
    compare(&program, Some(aside));
}
