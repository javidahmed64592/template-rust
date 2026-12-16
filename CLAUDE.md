# Template Rust

A GitHub template for Rust applications, with CI, documentation and release installers set up.
[rust-base-server](https://github.com/javidahmed64592/rust-base-server) follows the same layout and has its own copies of these files. Nothing updates them automatically, so copy changes across by hand.

## Layout

- `src/main.rs` - The application, and its tests
- `docs/maintenance_guide.md` - Development guide, included in the published documentation
- `deny.toml` - Allowed licences, and rules for dependencies
- `dist-workspace.toml` - What a release builds, and for which platforms
- `wix/main.wxs` - The Windows installer

## Rules That Are Easy to Break

- **`.github/workflows/release.yml` is generated.** Change `dist-workspace.toml` and run `dist generate` instead of editing it. CI fails if they don't match.
- **The IDs in `Cargo.toml` and `wix/main.wxs` must match,** and every project needs its own. Windows treats applications with the same IDs as one application.
- **Pushing a version tag publishes a release.** Merging doesn't.
- **The jobs `validate`, `build-docs` and `plan` are required checks on GitHub.** Renaming one blocks every pull request.

## Commands

```sh
cargo run                                    # Run the application
cargo test                                   # Run tests
cargo clippy --all-targets -- -D warnings    # Linting
cargo fmt                                    # Formatting
cargo deny check                             # Check dependencies
cargo doc --no-deps --open                   # Build and open the documentation
dist generate --check                        # Check that the release workflow is up to date
```

## Conventions

- Doc comments on everything, including modules and tests. `missing_docs` is a warning, and CI treats warnings as errors.
- The version must match in `Cargo.toml` and `Cargo.lock`.
