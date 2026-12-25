# 026-similar: Find similar

Done
- Engine query `select.similar` (crates/engine/src/core/similar.rs).
- App section in the Properties panel, Ctrl/Cmd+Shift+I, right-click, palette (crates/app/src/shell/similar.rs).
- Footprint Value and user fields editable for many parts (field.set, one undo).
- "Change footprints..." button when several parts are selected.
- Manual pages.

Left
- Build and tests on box kelvin-4, proof on demo boards, pictures, checks.

Decisions
- Schematic selection stays on the sheet in view; other sheets are counted, not selected.
- Kinds: footprint, track/arc, via, pad, board text, symbol, sch text, labels.
