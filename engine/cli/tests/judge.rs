//! `sweep --judge --json --solo`: the report has the groups and keys the judge's land and claim
//! measures are read from, one map per retro map, each with its no-claims control and three solo runs.

use std::process::Command;

#[test]
#[ignore = "a report: the whole sweep takes minutes; run it with --ignored"]
fn sweep_judge_json_has_the_claim_groups_and_keys() {
    let out = Command::new(env!("CARGO_BIN_EXE_sansfiat"))
        .args(["sweep", "--judge", "--json", "--solo"])
        .output()
        .expect("the sansfiat binary runs");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("the report is JSON");
    let maps = v["maps"].as_array().expect("a list of maps");
    assert_eq!(maps.len(), 7, "the retro maps");
    for m in maps {
        assert!(m["no_claims"]["doubt"]["lead_changes"].is_u64(), "{m}");
        assert!(m["standing"].get("on_land_200").is_none(), "Standing has no land part: {m}");
        assert!(m["standing"]["aligned_200"].is_f64() || m["standing"]["aligned_200"].is_null(), "{m}");
        assert!(m["motion"]["clans_left"].is_u64() && m["motion"]["claim_taken"].is_u64(), "{m}");
        let civs = m["land"]["civs_200"].as_array().expect("land per civ at +200");
        assert!(civs.iter().all(|c| c["claimed"].is_u64() && c["held"].is_u64() && c["guard"].is_f64()), "{m}");
        let solo = m["solo"].as_array().expect("the solo runs, with --solo");
        assert_eq!(solo.len(), 3, "one solo run per civ");
        assert!(solo.iter().all(|s| s["gain"].is_f64() && s["clans"].is_f64() && s.get("land").is_none()), "{m}");
        assert!(m["end"]["early"].is_boolean() && m["end"]["capitals_fallen"].is_u64(), "{m}");
        assert!(m["end"]["ranks"].is_object() && m["no_fight"]["end"]["over"]["why"].is_string(), "{m}");
        assert!(m["no_fight"]["end"]["over"]["turn"].is_u64(), "{m}");
        assert!(m["clans"]["total"]["won"].is_u64() && m["clans"]["civs"].is_object(), "{m}");
        let led = m["led"].as_array().expect("the led games");
        assert_eq!(led.len(), 3, "one led game per civ");
        for g in led {
            for who in ["auto", "idle", "reach"] {
                assert!(g[who]["standing"].is_f64() && g[who]["rank"].is_u64(), "{who}: {g}");
                assert!(g[who]["motion"]["won"].is_u64() && g[who]["motion"]["freed_from"].is_u64(), "{who}: {g}");
            }
            assert!(g["unled"]["standing"].is_f64() && g["unled"]["rank"].is_u64(), "{g}");
        }
    }
    let t = &v["total"];
    assert!(t["solo"]["above"].is_u64() && t["solo"]["civs"].is_u64(), "{t}");
    assert!(t["doubt"]["no_claims_lead_changes"].is_u64(), "{t}");
    assert!(t["motion"]["clans_joined"].is_u64(), "{t}");
    assert!(t["land"]["claimed_200"].is_f64() && t["land"]["guard_200"].is_f64(), "{t}");
    assert!(t["standing"]["aligned_200"].is_f64() && t["standing"].get("on_land_200").is_none(), "{t}");
    assert!(t["economy"]["store_mean"].is_f64() && t["economy"]["levy_per_turn"].is_f64(), "{t}");
    assert!(t["economy"]["turns_at_pack"].is_f64() && t["economy"]["largest_army"].is_f64(), "{t}");
    assert_eq!(t["health"]["panics"], 0, "{t}");
    assert!(t["led"]["reach_standing"].is_f64() && t["led"]["reach_over_auto"].is_f64(), "{t}");
    assert!(t["led"]["motion_reach"]["won"].is_u64() && t["led"]["motion_unled"]["trade"].is_u64(), "{t}");
    assert!(t["end"]["early"].is_u64() && t["end"]["of"] == 7, "{t}");
    assert!(t["end"]["turns_mean"].is_f64() && t["end"]["no_fight_capitals_fallen"].is_u64(), "{t}");
}

/// `judge --json` and the text carry the idle led civ: the same map, the led civ given no orders, and
/// the same Standing on every run.
#[test]
fn judge_has_an_idle_led_civ_the_same_on_every_run() {
    let dir = std::env::temp_dir().join("sansfiat-judge-idle");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("skirmish.json");
    let file = file.to_str().unwrap();
    let story = Command::new(env!("CARGO_BIN_EXE_sansfiat"))
        .args(["story", "skirmish", "--seed", "2", "--size", "small", "--civ", "1", "--turns", "12", "--save", file])
        .output()
        .expect("the sansfiat binary runs");
    assert!(story.status.success(), "{}", String::from_utf8_lossy(&story.stderr));
    let json = || {
        let out = Command::new(env!("CARGO_BIN_EXE_sansfiat")).args(["judge", file, "--json"]).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        serde_json::from_slice::<serde_json::Value>(&out.stdout).expect("the judgement is JSON")
    };
    let (a, b) = (json(), json());
    assert!(a["standing"]["idle"].is_f64() && a["standing"]["idle_rank"].is_u64(), "{}", a["standing"]);
    assert_eq!(a["standing"]["idle"], b["standing"]["idle"], "the idle Standing is the same on every run");
    assert_eq!(a["idle"], b["idle"], "the idle scores are the same on every run");
    let text = Command::new(env!("CARGO_BIN_EXE_sansfiat")).args(["judge", file]).output().unwrap();
    let text = String::from_utf8_lossy(&text.stdout);
    assert!(text.lines().any(|l| l.starts_with("led civ ") && l.contains("idle led civ")), "{text}");
    assert!(text.lines().any(|l| l.starts_with("end (game / control / idle): ") && l.contains(" rank ")), "{text}");
    assert!(
        a["standing"]["game_end"]["how"].is_string() && a["standing"]["idle_end"]["rank"].is_u64(),
        "{}",
        a["standing"]
    );
}
