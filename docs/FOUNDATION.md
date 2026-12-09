# Movies development foundation

| Document control | Value |
| --- | --- |
| Internal document revision | rev.1 |
| External document version | 1.0.0 |
| Last edited | 2026-12-09T18:30:52+00:00 |
| Status | Experimental source; not a release |

I will establish the native foundation with a pure, independently tested playback decision module and a loopback-only Axum diagnostic service. The initial capability model distinguishes unknown, compatible and incompatible values. It will preserve video when only audio or subtitle conversion is needed, select remux when the container alone is incompatible, and deny unavailable encoders, muxers or unqualified HDR/bandwidth output profiles. These decisions are synthetic policy tests, not codec probing, actual transcoding or production playback. The service exposes only health; it does not serve any private media or accept user mutations. No authentication, catalog, web application or deployment is implemented.

## Local development
Run `cargo test --workspace --locked`, `cargo fmt --all --check`, and `cargo clippy --workspace --all-targets --locked -- -D warnings` with the pinned toolchain. `cargo run --locked -p gc-movies -- playback demo` prints a synthetic audio-conversion plan. `cargo run --locked -p gc-movies -- server start 8096` binds loopback only. Stop the diagnostic service before leaving the test environment. The public health field `media_ready` is false.

## Next acceptance boundaries
I will implement verified authorization and persistent library ownership before serving actual files, then probe media through isolated workers, qualify codec/profile and output capability negotiation, and run actual bitstream preservation tests. No public binding, provider egress, production deployment, installed CLI, release or Anchor claim is authorized by this experimental increment.
