# Calculator

Slint is compiled at build time. Winit with the software renderer draws the window, and Windows provides the frame and window controls. The layout follows the GTK reference with the editor, parsed expression, result, panel tabs, and adjacent scientific and numeric keypads.

The default client area is 500 × 432 logical pixels with narrow edge padding. The numeric pad has five rows and equals spans the lower two rows at the far right. The compact layout shows the numeric pad, output base, and theme when the client aspect ratio is below 400:432. That ratio comes from 80% of the 500 × 432 preferred size at the preferred height. Layout dimensions use the smaller of client width divided by 400 and client height divided by 432. Typography follows width alone and keeps at least 90% of the design font size. The remaining space stretches along the longer axis. System DPI scaling still applies on top of the logical layout. On Windows, the Winit resize hook updates the viewport before a redraw during the interactive system sizing loop. The Slint geometry handlers also serve the headless runner and other platforms.

The editor starts focused. Enter and the on-screen equals key submit the expression. The keyboard equals key inserts an equality, and Escape clears the editor. Ordinary keypad input uses the native editor's caret and selection. Up and Down browse session history, and Down restores the draft after the newest entry. The History panel shows up to 100 results and lets the user reopen an expression. The Conversion and Functions panels insert presets into the expression. Changes to calculation modes refresh the preview and apply to the next submission.

Rust owns the worker lifecycle and the in-memory history model. The view holds the current text, mode selections, panel, and theme. A successful calculation updates the parsed and selectable result fields. An error leaves the last successful result visible. Native keyboard navigation and text selection remain available while an expression runs.


Typing queues a preview after 125 ms of idle time. A generation counter rejects responses from earlier edits and from jobs cancelled by explicit submission. The preview uses a separate lazy worker and updates only the visible parsed expression and result. An explicit submit records history and advances the committed answer. Blank or incomplete text falls back to the most recent committed result.

The debug script runner exercises the same Slint events and Rust workers with a minimal software window. It writes snapshots of the actual client area, and separates first off-screen frame timing from submitted calculation timing. The native title bar and desktop compositor are outside the snapshot.

The base and notation selectors open themed pickers. Keys ease into their hover and pressed colors and clip a short ripple to the button bounds. The clear-expression control uses a scalable, palette-tinted glyph vertically centered beside the input. The keypad keeps the DEL label for removing a character. The debug runner can advance the animation clock independently of engine jobs.
