# Agent lessons

Append only.

- When opening a GPUI Kit window with `cx.new`, import the `AppContext` trait explicitly if using selective imports.
- GPUI's application callback needs owned values. Move a title parsed from local JSON into the callback.
- Check the Git index and HEAD after `bd init`. This version auto-committed unrelated skill files during parallel setup. Undo only the init commit while preserving the working tree.
- Use `cargo tree --target <triple>` to verify the active GPUI backend. The lockfile and raw metadata can retain inactive GPUI Fast packages.
