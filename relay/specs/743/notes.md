# #743 notes for the next designer

- Matches seat the build against the base planner, which never defends its clans, so any clan-taking AI rates above
  0.5 there. A rated opponent that defends (the planner fix, or `rival.rs` counted in the rating) would make rushing cost.
- stages.py's eight trials are all "take" outcomes; mirror them with restraint twins or weigh them so a habit gets half.
- p03/p04/p10-return, p06-take and p11-stay score alike for every planner (puzzles.md); retune or strike before sign-off.
- P7t/P8t should stage from a set position: a text view can't show a stage, so the CLI needs a way to start `play` from
  a StageSpec (an engine change, a fix outside this piece).
- `sweep --judge` takes 19 min on the planner fix; P12 needs a cheaper read (fewer maps or turns) to keep AC2.
