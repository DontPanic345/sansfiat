# #547 QA tables: the AI's games (all civs on the AI, 200 turns past the pick)

Made by `qa/audit.mjs` through the wasm Sim, one turn at a time: piece = today's main; control = `before-547` built to wasm in TMP. Raw JSON in `qa/audit/`.

| map | run | clan civ changes by cause | lone army on unaligned home: won | lone army on rival home: freed | own kept | 2 civs on a home: changes | changes with no event | land joins | Standing vs formula, max error | final Standing |
|---|---|---|---|---|---|---|---|---|---|---|
| small 2 | control | civ fell 37, join:gift 1, join:land 20, join:trade 1, left:land 2 | 1/24 | 1/31 | 163/163 | 0/5 | 0 | 22 | 5.6e-17 | 453 0.370, 454 0.000, 455 0.078 |
| small 2 | piece | freed 7, join:army 10, join:gift 2, left:gift 1 | 10/10 | 7/7 | 412/412 | 0/1 | 0 | 0 | 1.1e-16 | 453 0.305, 454 0.284, 455 0.059 |
| small 3 | control | civ fell 4, join:land 50, left:land 3 | 0/9 | 1/7 | 245/245 | 0/0 | 0 | 53 | 2.2e-16 | 174 0.545, 175 0.186, 176 0.000 |
| small 3 | piece | civ fell 3, join:army 6, join:gift 1 | 5/5 | 0/1 | 201/201 | 0/0 | 0 | 0 | 2.8e-17 | 174 0.181, 175 0.089, 176 0.000 |
| small 6 | control | civ fell 40, join:land 23, join:trade 7, left:land 4 | 0/4 | 2/6 | 34/34 | 0/0 | 0 | 27 | 0.0e+00 | 410 0.248, 411 0.000, 412 0.000 |
| small 6 | piece | freed 1, join:army 10, join:gift 1, join:trade 4 | 10/10 | 1/1 | 520/520 | 0/0 | 0 | 0 | 2.8e-17 | 410 0.164, 411 0.100, 412 0.183 |
| medium 8 | control | join:land 21 | 0/43 | 0/0 | 245/245 | 0/0 | 0 | 21 | 0.0e+00 | 744 0.158, 745 0.033, 746 0.085 |
| medium 8 | piece | join:army 4 | 4/4 | 0/0 | 168/168 | 0/0 | 0 | 0 | 0.0e+00 | 744 0.117, 745 0.038, 746 0.069 |
| medium 9 | control | join:gift 1, join:land 30 | 0/15 | 0/0 | 266/266 | 0/0 | 0 | 30 | 2.8e-17 | 590 0.078, 591 0.154, 592 0.196 |
| medium 9 | piece | join:army 2, join:gift 4 | 2/2 | 0/0 | 631/631 | 0/0 | 0 | 0 | 0.0e+00 | 590 0.057, 591 0.116, 592 0.039 |

Freed clans (piece): 
- small 2: {'total': 7, 'then_won_army': 1, 'then_joined_gift_trade': 0, 'still_free_at_end': 0, 'retaken_by_from': 0, 'leaning_grew': 0}
- small 3: {'total': 0, 'then_won_army': 0, 'then_joined_gift_trade': 0, 'still_free_at_end': 0, 'retaken_by_from': 0, 'leaning_grew': 0}
- small 6: {'total': 1, 'then_won_army': 0, 'then_joined_gift_trade': 0, 'still_free_at_end': 1, 'retaken_by_from': 0, 'leaning_grew': 1}
- medium 8: {'total': 0, 'then_won_army': 0, 'then_joined_gift_trade': 0, 'still_free_at_end': 0, 'retaken_by_from': 0, 'leaning_grew': 0}
- medium 9: {'total': 0, 'then_won_army': 0, 'then_joined_gift_trade': 0, 'still_free_at_end': 0, 'retaken_by_from': 0, 'leaning_grew': 0}
