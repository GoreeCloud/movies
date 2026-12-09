# Features

| Document control | Value |
| --- | --- |
| Internal document revision | rev.2 |
| External document version | 1.0.0 |
| Last edited | 2026-12-09T18:26:30+00:00 |
| Status | Planning baseline |

Implemented application capabilities: none verified. Planned: media indexing, multiple cuts/editions, artwork and metadata, search, profiles, child permissions, watchlists, direct play/remux/adaptive transcoding, HDR/audio/subtitles, DVR/EPG, offline downloads, watch parties, source federation (Media Mesh), fingerprints (Media DNA), Scene Search, Library Health, Channel Studio, Seamless Handoff, Cinema Mode, Smart Vault, Playback Doctor, optional local/remote AI, browser companion, REST/CLI/MCP and operator controls. All depend on applicable compatibility, permissions and license review.

## Planned acceptance behavior

I will preserve compatible video when only audio conversion is required, present explicit playback reason codes, verify selected-track offline packages, and keep library entries intact when storage is temporarily unavailable. Media Mesh will federate authorized sources and fail over only across verified equivalent editions. Media DNA will distinguish duplicates from different cuts. Scene Search and optional inference must honor library permissions. Channel Studio will schedule authorized media; Cinema Mode and Seamless Handoff remain opt-in; Smart Vault will manage derivatives without silently deleting originals; Playback Doctor will provide redacted diagnostics. Core playback remains independent of external providers. Native clients and codec/HDR capabilities require separate device qualification.
