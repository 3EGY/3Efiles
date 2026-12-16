# gpui-pre 0.3.11, vendored for 3Efiles

The crates.io release of `gpui-pre` 0.3.11, unchanged except for a right-to-left layout:

- `src/rtl.rs` (new): `set_layout_rtl` / `layout_rtl`, and the mirroring helpers.
- `src/taffy.rs`, `layout_bounds`: while the layout is right to left, every node's x is mirrored inside its parent (across the
  parent's width, or its content's width when that is wider). An absolutely positioned node with a `left` or `right` offset keeps
  its physical place, as in CSS.
- `src/elements/text.rs`, `paint_lines`: text aligned left is drawn aligned right and the other way round.
- `Cargo.toml`: the `[[example]]`, `[[test]]` and `[[bench]]` targets are removed (their files are not vendored).

The application (`crates/rf-app/src/i18n.rs`, `set`) turns it on for Arabic, Hebrew and Persian. To update GPUI, copy the new
release here and apply the same changes; `Cargo.toml` patches `gpui-pre` to this folder.
