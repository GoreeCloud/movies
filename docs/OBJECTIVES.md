# Objectives

| Document control | Value |
| --- | --- |
| Internal document revision | rev.2 |
| External document version | 1.0.0 |
| Last edited | 2026-12-09T18:26:30+00:00 |
| Status | Planning baseline |

I will build a native, independent, privacy-first personal media experience: no advertising, no core paywalls, local playback without internet, portable library state, preserved original media, precise playback decisions, measurable diagnostics and accessible premium interfaces. Initial qualified targets: local startup <2 s, cached p95 API <100 ms, cached p95 search <300 ms, 100k+ media items, cancelled job cleanup <5 s. Targets are not achieved benchmarks. Compare Jellyfin, Plex and Emby under matched fixtures; no unsupported competitor claims. Respect content rights, open-source provenance and secure development.

## Evidence-linked engineering objectives

- [Plex remote playback requirements](https://support.plex.tv/articles/requirements-for-remote-playback-of-personal-media/): independently administered secure remote access without feature paywalls.
- [Jellyfin #15988](https://github.com/jellyfin/jellyfin/issues/15988): regression fixture for preserving compatible video during audio conversion.
- [Emby Premiere](https://docs.emby.media/premiere.html): offline viewing and selected-track integrity without paid tiers.
- [Emby subtitle report](https://emby.media/community/topic/149096-subtitles-desync-after-every-pauseresume-on-transcoded-playback/): pause/resume and seek timestamp alignment fixture.

Public issue reports are evidence of reports, not independently reproduced current defects. Verify affected versions, reproduction, comparative conditions and resolution status before asserting superiority. Preserve provenance and evaluate dependency licenses before reuse.
