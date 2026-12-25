# 026-merge: merge two people's work

## Done
- Join engine: `crates/engine/src/vcs/three_way/` (text tree by UUID, untouched items keep their bytes, fills dropped and remade, checks for errors neither side had).
- `vcs.pull` joins design files and takes `take`; clashes change nothing.
- `kelvin merge BASE OURS THEIRS -o OUT`, `kelvin merge --install [--yes]`.
- `kelvin.conflicts` also works on files git left unmerged.
- App: clash view on the compare canvas (`crates/app/src/vcs/clash.rs`), scene `vcs-clash`.

## Decisions
- Clashes are asked before git writes anything, so cancel needs no restore.
- `pull.rebase=true` keeps the old behaviour (no joining).
- Track, arc and wire geometry is one field; point lists and a symbol's drawing units are taken whole.

## Evidence
- 200 random pairs: `~/kelvin-build/026/merge/prove.py` on the box (numbers in the report).
- Picture: `~/kelvin-build/026/merge/clash.png`.
