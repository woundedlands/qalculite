# Project rules

- Start with [dev.md](dev.md). Keep stable module decisions in linked English `dev.md` files.
- Organize shared infrastructure under `src/core/<module>/` and user-facing features under `src/modules/<module>/`. Keep Slint components beside their feature. Split substantial components into focused files and keep small helpers with their callers.
- Document current behavior and the reasons behind decisions. Update stale statements in place. Record significant design decisions after acceptance.
- Use English in source and documentation and Russian in conversation.
- Keep Slint presentation, Rust orchestration, and libqalculate evaluation separate. Implement calculator semantics in the engine integration.
- Keep the startup path free of engine initialization and user-data reads. Measure launch and first calculation independently.
- Verify the repository, maintainers and build scripts of new direct dependencies. Pin exact versions and keep Cargo.lock in Git.
- Exercise regression-prone behavior through the real engine. Keep upstream references in `ref_ignore/`.
