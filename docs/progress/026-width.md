# 026-width: signal types, trace widths and marks

## Done
- engine: `board.set_signal_type` (one undo step), `board.signal_widths`, `board.signal_marks` (`core/signal_type.rs`, `pcb/signal_marks.rs`)
- app: Signal type section in the side panel (and a button while routing), Signals tab in Checks, canvas marks
- manual pages

## Left
- compile, tests, pictures, demo board proof

## Decisions
- Nets of the class Default get a new class named for the signal; other classes keep their name and the report lists the other nets they hold.
- A rule is a KiCad tuning profile plus the class's own width, so no new file tokens.
- Marks are Kelvin's own, only shown while the Signals tab is open.
- A narrower track of at most 1 mm that ends on a pad (neck down) is not marked.
