# AGENTS.md — SigmaOS-arch-news

Machine-readable rules for AI agents working in this repository.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- Single `main` branch; feature branches only for work needing tests,
  merged after tests pass.
- No `unsafe` code (crate has `#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Docs live in the GitHub Wiki; keep `docs/` minimal staging content.
- Follow SOLID, DRY, KISS, YAGNI; fail-fast errors; secure defaults.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.

## Current Working & Connection Status

**Status**: Stable and operational
**Purpose**: Arch news feed and announcement management for system updates
**Interconnects with**:
- SigmaOS-arch-update (update notifications)
- SigmaOS-notification-center (desktop notifications)
- SigmaOS-pacman (package update correlation)
- SigmaOS-reflector (mirror-related news)

## AI Agent Rules for Future Development

1. **Architecture**: Maintain feed-first design with author tracking and timestamps
2. **Testing**: Add integration tests with RSS/Atom feed parsing
3. **Performance**: Optimize for large news feeds (1000+ items)
4. **Security**: Validate URLs to prevent SSRF attacks
5. **Interconnectivity**: Integrate with SigmaOS-notification-center for auto-display

## Inspiration from Open Source Components

Architecture inspired by:
- Arch Linux News (announcement feed)
- Debian News (news aggregation)
- Fedora Updates System (release notes)
