//! The judge's Reach player on small seed 2, Red: its opening is a legal raise then a claim, and the
//! lines it prints replayed through `play` reach the Standing it reports.

use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

fn sansfiat(args: &[&str], input: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_sansfiat"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the sansfiat binary runs");
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "sansfiat {args:?} failed: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn reach_opening_replays_through_play() {
    let out = sansfiat(&["reach", "--seed", "2", "--size", "small", "--civ", "1", "--turns", "3"], "");
    let lines: Vec<&str> = out.lines().filter(|l| l.starts_with('{') || *l == "end").collect();
    assert!(lines[0].starts_with("{\"type\":\"raise\""), "{:?}", lines[0]);
    assert!(lines[1].starts_with("{\"type\":\"claim\""), "{:?}", lines[1]);
    assert_eq!(lines[2], "end");
    let reported: f64 =
        out.lines().last().unwrap().split("Standing ").nth(1).unwrap().split(',').next().unwrap().parse().unwrap();
    let dir = std::env::temp_dir().join("sansfiat-reach-test");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let game = dir.join("g.json").to_string_lossy().into_owned();
    sansfiat(&["play", "--game", &game, "--seed", "2", "--size", "small", "--civ", "1"], "");
    let view = sansfiat(&["play", "--game", &game], &(lines.join("\n") + "\n"));
    let last = view
        .lines()
        .rev()
        .find(|l| l.starts_with("  civ 453 Red ") && l.contains("rank"))
        .expect("Red's Standing line");
    let share: f64 = last.split("Red ").nth(1).unwrap().split('%').next().unwrap().parse().unwrap();
    assert!((share - reported * 100.0).abs() < 0.06, "{share} against {reported}");
}
