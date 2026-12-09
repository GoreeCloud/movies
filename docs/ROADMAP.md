# Roadmap

| Document control | Value |
| --- | --- |
| Internal document revision | rev.2 |
| External document version | 1.0.0 |
| Last edited | 2026-12-09T18:26:30+00:00 |
| Status | Planning baseline |

## Delivery gates

1. Core native service, SQLite, authentication, authorization, API/CLI and secure deployment; web/PWA is part of the joint initial delivery priority.
2. Library and media engine: read-only ingestion, metadata/search, direct play, remux, selective track conversion, adaptive video and hardware matrix.
3. Cinematic web/PWA, player, profiles and operator workspace, accessible browser E2E and offline limitations.
4. Native Android and iOS, adaptive tablets/foldables, verified offline tracks and progress reconciliation.
5. Native Linux, Windows and macOS in order, with individual packaging, playback and accessibility evidence.
6. TV and companion platforms, DVR/EPG and casting; server-side DVR foundations may precede client delivery.
7. Federation, scene search, virtual channels, diagnostics, optional AI, browser companions and interoperability.
8. Security, provenance, migration, performance, restore and applicable platform integration gates; no release claim without evidence.

Historical and competitor-reported failure modes inform regression tests: authorization on private streams and artwork, actual browser login, OCI/rootless deployment, HLS output, disconnected storage, cancellation, audio-only conversion and subtitle timeline continuity. No dates or implementation claims.
