# Qalculite

Qalculite is a native desktop frontend for libqalculate. Qalculate GTK is the behavior reference, and Windows is the initial target. Keep the first window responsive without resolving the engine or reading user data.

- [Calculator interface and application state](src/modules/calculator/dev.md)
- [Themes](src/modules/theme/dev.md)
- [Settings](src/core/settings/dev.md)
- [Engine integration](src/core/engine/dev.md)
- [Windows packaging](packaging/windows/dev.md)

## Source layout

Place shared infrastructure in `src/core/<module>/` and user-facing features in `src/modules/<module>/`. Keep Slint components beside their feature. Keep reusable core code independent of Slint and feature state.

Group code by responsibility. Give substantial components their own files and keep small helpers together with their callers. Extract shared code when it removes duplication or clarifies ownership. Avoid wrappers that just rename an existing call. Put stable module decisions next to the implementation and update the linked notes when behavior changes.

## Build on Windows

Install stable Rust and the MSVC C++ Build Tools. From the repository root, run:

```powershell
.\build.ps1 debug
.\build.ps1 release
.\build.ps1 release -Installer
```

The script prints the executable path and places the vendored engine next to it. Cargo uses the locked Rust dependencies and downloads missing crates on the first build. The installer is generated under `outputs\`.

To run the headless UI scenario against the debug build, pipe the output so PowerShell waits for the Windows GUI process:

```powershell
.\target\x86_64-pc-windows-msvc\debug\qalculite.exe --ui-script src/modules/calculator/smoke.ui | Out-Host
```

Use `type`, `press`, `click`, and `move` for input. `wait-preview` and `wait` wait for evaluation. `advance 120` advances animations by 120 milliseconds. Use `resize 350 432` to change the client size and `screenshot work/name.bmp` to capture it. See [the example scenario](src/modules/calculator/smoke.ui) for assertions.

## Verification

Check the equivalent GTK workflow in `ref_ignore/`. Exercise expression semantics through the actual installed engine. Use debug builds for routine iteration and a directly launched binary for timing. Record window visibility, first usable frame, and first calculation separately. Identify the build profile alongside measurements.

