# Main pilot — 15 of 8,276 mutants

Control 9632c05. Fourteen rows are from the original sample and one is the CLI-only --diff witness. Build-34 replaces this pilot view after reconciling the full manifest.

| Outcome | Mutants |
|---|---|
| CaughtMutant | 11 |
| MissedMutant | 4 |
| Caught by a test outside the pins | 11 |

| Test binary | Catches | Alone (pins aside) |
|---|---|---|
| `sansfiat::save` | 7 | 0 |
| `engine::day` | 5 | 0 |
| `sansfiat::play` | 5 | 0 |
| `engine::civs` | 4 | 0 |
| `engine::clans` | 4 | 0 |
| `engine::leaning` | 4 | 0 |
| `engine::scout_orders` | 4 | 0 |
| `engine::script` | 4 | 0 |
| `engine::stage_list` | 4 | 0 |
| `engine::units` | 4 | 0 |
| `sansfiat::inspect` | 4 | 1 |
| `engine::claim` | 3 | 1 |
| `engine::events` | 3 | 0 |
| `engine::judge` | 3 | 0 |
| `engine::land` | 3 | 0 |
| `engine::notes` | 3 | 0 |
| `engine::scout_errand` | 3 | 0 |
| `engine::stage` | 3 | 0 |
| `engine::towns` | 3 | 0 |
| `engine::world` | 3 | 0 |
| `sansfiat::bin/sansfiat` | 3 | 0 |
| `sansfiat::judge` | 3 | 0 |
| `sansfiat::story` | 3 | 0 |
| `engine` | 2 | 0 |
| `engine::cases` | 2 | 0 |
| `engine::closed` | 2 | 0 |
| `engine::festivals` | 2 | 0 |
| `engine::fields` | 2 | 0 |
| `engine::fight` | 2 | 0 |
| `engine::goods` | 2 | 0 |
| `engine::inspect` | 2 | 0 |
| `engine::lots` | 2 | 0 |
| `engine::map` | 2 | 0 |
| `engine::markets` | 2 | 1 |
| `engine::orders` | 2 | 0 |
| `engine::over` | 2 | 0 |
| `engine::planner` | 2 | 0 |
| `engine::pregame` | 2 | 0 |
| `engine::ring` | 2 | 0 |
| `engine::rivers` | 2 | 0 |
| `engine::save` | 2 | 0 |
| `engine::scout` | 2 | 0 |
| `engine::stage_fact` | 2 | 0 |
| `engine::stats` | 2 | 0 |
| `engine::stores` | 2 | 0 |
| `engine::wear` | 2 | 0 |
| `sansfiat::bench` | 2 | 0 |
| `sansfiat::digest_game` | 2 | 0 |
| `engine::actors` | 1 | 0 |
| `engine::alerts` | 1 | 0 |
| `engine::army` | 1 | 0 |
| `engine::exchange` | 1 | 0 |
| `engine::market` | 1 | 0 |
| `engine::outlook` | 1 | 0 |
| `engine::pass` | 1 | 0 |
| `engine::planner_clans` | 1 | 0 |
| `engine::reach` | 1 | 0 |
| `engine::settle` | 1 | 0 |
| `engine::settling` | 1 | 0 |

## Missed

- `core/src/exchange.rs:161:14: replace -= with /= in pay_plan`
- `core/src/judge_ring.rs:51:30: replace += with *= in SupplyCiv::add`
- `core/src/judge_towns.rs:155:9: replace Towns::pick -> Towns with Default::default()`
- `core/src/lots.rs:133:23: replace > with >= in cleared`
