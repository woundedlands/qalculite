# Settings

Window preferences are stored in a flat JSON object at `%LOCALAPPDATA%\Qalculite\settings.json` on Windows. `QALCULITE_SETTINGS_PATH` overrides the path. Each missing or invalid field leaves the corresponding default intact. The existing object is merged on save so new or unfamiliar keys survive a round trip. Malformed JSON remains available for repair. Writes replace the file after writing a temporary sibling.

The calculator schedules a background read after showing its window. It restores settings only for groups of controls that have stayed at their initial values. Normal window dimensions are logical pixels, and screen positions are signed physical pixels. A saved position is applied on Windows when the title bar still reaches a connected display. Maximized mode retains previously saved normal bounds. The theme is saved by name, which keeps saved preferences valid when built-in palettes are reordered.

`serde_json` 1.0.154 was already pinned transitively. The direct dependency uses the same exact version from the [serde-rs/json repository](https://github.com/serde-rs/json), maintained by David Tolnay. The packaged build script sets the architecture-specific parser arithmetic width.

