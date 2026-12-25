# Lane 026-kicad11-drc: KiCad 11's checks on KiCad 11 files

Branch `026-kicad11-drc`, box `kelvin-f-3`. Gate: `board.kicad11` / `kicad11_rules_note()` (file newer than KiCad 10). KiCad 10 files keep today's checks.

## Done (not yet compiled)
- DRC: `line_width` (renamed `text_thickness`, also graphic and text box line widths), `copper_outside_board`, netclass rule names in messages, off-board text and silk skipped, disabled-layer text skipped.
- Project schema 4: `min_silk_line_width` and `line_width` read and written; unknown severities kept on save.
- ERC: `empty_label_name`, `empty_power_value`, `wired_implicit_power`.

## Left
- Compare table against KiCad 11.0.0-rc1 (needs the box), then the incremental scenarios.

## Not ported
- Parity "Exclude from simulation": Kelvin does not read the footprint attribute yet (reported as incomplete check).
- KiCad 11's new connectivity engine and rewritten clearance provider: only differences seen on real boards are ported.
