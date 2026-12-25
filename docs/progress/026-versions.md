# 026-versions

## Done (not yet built)
- Engine `variant.compare` query (`core/variant_compare.rs`), factory files per version (`fab/versions.rs`).
- `kelvin pcb fab --all-versions`, `kelvin.fab({all_versions: true})`, app export form, compare panel with marks (`shell/versions.rs`).
- Manual page.

## Left
- Build, keyboard manual, demo project with three versions, kicad-cli proof, pictures, checks.

## Decisions
- Plain KiCad files only for all versions (no board house preset).
- Parts not fitted are left out of the parts list and position file, crossed out in the drawings.
- Main version is a folder named "Main". Choosing a version in the fields table opens the comparison.
