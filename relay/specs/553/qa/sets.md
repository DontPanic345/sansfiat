# Beer on beside off, on maps nobody had run (`relay/specs/553/beer.rs`, the control is `Config.beer` off)

Pick to +200, every civ on the AI. Capital towns and clans at a civ's markets at +200, summed over the maps.

| Maps | Capital towns off→on | Clans at civ markets off→on | Their means | Starving % | People |
|---|---|---|---|---|---|
| small 100–123 | 6→11 | 916→929 | 843→923 | 5.20→5.23 | 16741→16214 (−3.1%) |
| small 124–147 | 2→10 | 791→924 | 740→873 | 5.18→**5.72** | 17134→16851 (−1.7%) |
| small 200–223 | 6→14 | 943→1064 | 833→950 | 5.02→5.47 | 18476→17963 (−2.8%) |
| medium 100–107 | 6→11 | 365→450 | 297→373 | 3.80→**4.39** | 14840→14200 (−4.3%) |
| retro seven (rerun) | 3→6 | 285→413 | 236→348 | 4.36→4.77 | 11148→10769 (−3.4%) |

Medium seeds: the same harness with `"small"` replaced by `"medium"` in its map list (`FROM=100 SMALL=8`).
Bold: over build-3's half-point bound on starving.
