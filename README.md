[![Rust](https://img.shields.io/badge/Rust-1.95.0-blue?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![CI](https://img.shields.io/github/actions/workflow/status/javidahmed64592/template-rust/ci.yml?branch=main&style=flat-square&label=CI&logo=github)](https://github.com/javidahmed64592/template-rust/actions/workflows/ci.yml)
[![Docs](https://img.shields.io/github/actions/workflow/status/javidahmed64592/template-rust/docs.yml?branch=main&style=flat-square&label=Docs&logo=github)](https://github.com/javidahmed64592/template-rust/actions/workflows/docs.yml)
[![Release](https://img.shields.io/github/actions/workflow/status/javidahmed64592/template-rust/release.yml?style=flat-square&label=Release&logo=github)](https://github.com/javidahmed64592/template-rust/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

<!-- omit from toc -->
# Template Rust Repository

This repository can be used as a template for a Rust application.

<!-- omit from toc -->
## Table of Contents

- [What's Included](#whats-included)
- [Implementation Guide](#implementation-guide)
- [Releasing](#releasing)
- [License](#license)

## What's Included

- **CI:** formatting, linting, tests, and a check of dependencies' licences and known vulnerabilities
- **Documentation:** built from the code's comments and published to GitHub Pages
- **Releases:** installers for Linux, macOS and Windows, built by [dist](https://axodotdev.github.io/cargo-dist) when a version is tagged

## Implementation Guide

1. Select **Use this template** on GitHub, and clone the new repository.
2. In `Cargo.toml`, change `name`, `description`, `repository` and `homepage`.
3. In `wix/main.wxs`, replace `template_rust`, the description and the repository link with your own. This file describes the Windows installer.
4. Run `uuidgen | tr a-z A-Z` twice to make two new IDs. Use them for `upgrade-guid` and `path-guid` in `Cargo.toml`, and for the matching `UpgradeCode` and `Path` component in `wix/main.wxs`. Windows uses these IDs to tell applications apart, so **two applications that share them replace each other when installed.**
5. Run `dist generate --check` and `cargo build` to check the changes. The build also updates `Cargo.lock`.
6. Replace this README, and change the repository name in its badges.
7. Update `CLAUDE.md` and `docs/maintenance_guide.md` to describe your project.
8. On GitHub, select **Settings > Pages > Source: GitHub Actions** to publish the documentation.

Adding a dependency can fail the licence check, because `deny.toml` only allows MIT to begin with. Add the licences that you accept to its `allow` list.

## Releasing

Change the version in `Cargo.toml`, run `cargo build` to update `Cargo.lock`, and merge it. Then tag the merged commit:

```sh
git tag v0.1.0
git push origin v0.1.0
```

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
