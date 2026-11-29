# Windows packaging

The repository's `build.ps1` builds the x64 MSVC target with Cargo and extracts the committed engine payload next to the executable. Release builds link the MSVC runtime statically. The installed application finds its engine in the private `engine` directory. The engine process starts only when the calculator needs it.

Run `.\build.ps1 release -Installer` to produce a versioned installer under `outputs\`. The script uses an installed Inno Setup or prepares the pinned, checksum-verified [Inno Setup 6.7.4 compiler](https://github.com/jrsoftware/issrc/releases/tag/is-6_7_4) in `work\`. `-InnoCompiler` selects an explicit compiler path. The setup installs per user and registers a single Qalculite shortcut and uninstall entry. The installer includes the binary, engine, and notices and requires no network access.

Publish the generated setup executable as an asset on the version's [GitHub Release](https://github.com/woundedlands/qalculite/releases). Keep the matching source and [vendored engine provenance](../../vendor/qalculate/README.md) available with the release.

The original GTK artwork is credited in [third-party.txt](third-party.txt). Slint embeds the PNG used by the window. The Windows SDK resource compiler packages the same artwork into the executable resource. Regenerate the resource from the repository root if the ICO changes.

```powershell
rc.exe /nologo /fo packaging/windows/qalculite.res packaging/windows/qalculite.rc
```

