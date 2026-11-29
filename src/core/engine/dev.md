# Engine

The calculator starts an engine worker on the first nonempty submission. The worker discovers and starts `qalc` at that point and owns the committed subprocess for the window. The process retains answers and variables across calculations. A transport failure resets the process and its state. The engine module has no Slint dependency.

The shipped Qalculate CLI accepts UTF-8 in command-file mode and flushes when a line completes. The integration submits a single expression and then sends a command to delimit the response without changing the last answer. On Windows, ASCII mathematical symbols in the CLI display preserve its UTF-8 pipe output. The adapter separates the parsed expression, result, warnings, and errors for the view. Calculation semantics, including precedence, units, implicit multiplication, and conversion clauses, come from libqalculate. The adapter protects CLI command boundaries and rejects embedded line breaks and unbounded responses.

The worker applies fixed engine options for exactness, fraction display, notation, angle units, and output base. A four-second response deadline also covers first engine initialization. Native library bindings would remove the dependency on the CLI's formatted output and make richer result metadata possible.

Regression tests use the installed `qalc` through the same session API as the application. The Windows build script supplies a sibling engine directory from the vendored runtime archive. Use `QALCULITE_QALC` to select a different executable for development.


The live preview uses a second subprocess created after typing, with a separate, empty Qalculate user directory. The first response allows time for a cold engine to load, and subsequent previews have a shorter deadline. This keeps partial expressions out of the committed answer and variables. Session references, assignments, and functions with side effects are reserved for explicit submission. Preview diagnostics are suppressed while the expression is incomplete. Full parity for previews of session variables depends on native evaluation that can read the active session without mutating it.
