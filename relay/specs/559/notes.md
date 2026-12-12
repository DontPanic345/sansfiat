# Runner notes

Use spec.md, campaign.md and the brief matching the build number. The pilot's 15 records in mutants/main.jsonl predate the full sharded worker. Import each with the original control SHA and full-suite evidence, or rerun its identity when that evidence is missing. matrix-main.md is partial until build-34 publishes the reconciled matrix. No branch observations come from that pilot.

Keep CARGO_PROFILE_DEV_DEBUG=0 for mutation runs. Timing uses the normal workspace profiles on every revision. A clean baseline and the same runner/test configuration precede mutation measurements. Only sansfiat::save holds permanent digest pins; nextest names for CLI unit binaries can differ from names displayed in timing tables.

The prior spec-review identified both owner decisions. The reply includes the salt fix in #559 and requires a full campaign. spec-review.md and salt.md record the experimental checks; the implementation belongs to build-1.

The follow-up verifies the fractional replay counterexample in check-replay.rs and both real encounters needed by win.mjs. See spec-review.md and salt.md. The owner's reply covers salt and the complete mutation campaign. The two new scope questions concern the workspace JSON reader and the P-owned win.mjs fixture. The measurement workflow still needs one-time installation or an equivalent pool before build-2 can complete its live smoke run.
