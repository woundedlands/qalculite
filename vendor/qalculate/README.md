# Qalculate Windows runtime

`windows-x64-5.9.0.zip` contains the original 64-bit Qalculate 5.9.0 CLI, Gnuplot, their local DLL dependency closure, and upstream definitions and license files. The archive is part of the repository so building or installing Qalculite requires no separate engine download.

- [Qalculate 5.9.0 release and source links](https://github.com/Qalculate/libqalculate/releases/tag/v5.9.0)
- [Official Windows x64 portable archive](https://github.com/Qalculate/libqalculate/releases/download/v5.9.0/qalculate-5.9.0-x64.zip)
- [libqalculate 5.9.0 source archive](libqalculate-5.9.0.tar.gz)

The official portable archive SHA-256 is `0e2e187c45f149edf05fd76d81af65b28be71a17304945824a43a8adcf2b3d20`. The official source archive SHA-256 is `94d734b9303b3b68df61e4255f2eddeee346b66ec4b6e134f19e1a3cc3ff4a09`. Both match the release metadata.

From the repository root, run `.\packaging\windows\vendor-engine.ps1 -UpstreamArchive <official-zip>` to select the runtime files again. The script follows the PE imports and retains the engine definitions and original licensing files.

