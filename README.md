# GoreeCloud Movies

| Document control | Value |
| --- | --- |
| Internal document revision | rev.3 |
| External document version | 1.0.0 |
| Last edited | 2026-12-09T18:32:23+00:00 |
| Status | Planning baseline |

My media. My server. My cinema.

A planned native, open-source, self-hosted video and entertainment platform for personal media libraries, cinematic discovery, efficient playback, live TV/DVR, offline access, privacy-first profiles and optional intelligent media features. No advertising, paywalls or mandatory cloud login for local playback. An experimental native Rust foundation exists in this source revision; no complete media application, release or deployment is available.

See [roadmap](docs/ROADMAP.md), [features](docs/FEATURES.md) and [objectives](docs/OBJECTIVES.md).

Original GoreeCloud code and repository documentation are licensed under GNU AGPL version 3 or (at your option) any later version (AGPL-3.0-or-later). See LICENSE. Third-party works retain their own terms; no upstream source imported in this baseline.

## Product and development direction

I will deliver the self-hosted native service and premium web/PWA as joint first priority, followed by mobile, desktop (Linux, Windows, macOS), then TV and wearable companions where qualified. The server will use a modular Rust architecture with isolated media processing, read-only originals by default, local accounts, optional identity and AI integrations, and versioned API/CLI/MCP access. Supported clients, dependencies and performance remain subject to tests and release qualification.

See [experimental foundation](docs/FOUNDATION.md) for local test commands and the limits of the diagnostic service.
