# Themes

`palette.slint` contains the shared semantic color roles and the ordered palette list. The Theme button cycles through the list immediately. Light is first, followed by Dark and Dusk.

Add a named entry to the palette list to define another theme. The window and its controls read the same roles, and hover and press colors are derived from each palette. Palette selection is saved by name. Compiling palettes into the application provides a default theme immediately while settings load after the window is shown.

