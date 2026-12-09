// SPDX-License-Identifier: AGPL-3.0-or-later
#![forbid(unsafe_code)]

//! Pure, deterministic planning for a synthetic capability contract.
//! Inputs are server-validated facts, not untrusted client assertions.
//! No encoder or actual streaming is performed here.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compatibility {
    Compatible,
    Incompatible,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtitleMode {
    None,
    ClientRendered,
    Convertible,
    RequiresBurnIn,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    pub video: Compatibility,
    pub audio: Compatibility,
    pub container: Compatibility,
    pub display: Compatibility,
    pub bandwidth: Compatibility,
    pub subtitle: SubtitleMode,
    pub can_encode_video: bool,
    pub can_encode_audio: bool,
    pub can_remux: bool,
    pub can_convert_subtitles: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackAction {
    Preserve,
    Convert,
    BurnIn,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    DirectPlay,
    Remux,
    SelectiveTranscode,
    AdaptiveVideo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    VideoIncompatible,
    AudioIncompatible,
    ContainerIncompatible,
    DisplayIncompatible,
    InsufficientBandwidth,
    SubtitleConversion,
    SubtitleBurnIn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blocked {
    UnknownCapabilities,
    VideoEncoderUnavailable,
    AudioEncoderUnavailable,
    RemuxUnavailable,
    SubtitleConverterUnavailable,
    // An HDR/display or bandwidth mismatch needs a qualified output profile,
    // not an assumption that generic re-encoding guarantees compatibility.
    OutputProfileUnqualified,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub mode: Mode,
    pub video: TrackAction,
    pub audio: TrackAction,
    pub subtitle: TrackAction,
    pub reasons: Vec<Reason>,
}

pub fn negotiate(c: Capabilities) -> Result<Plan, Blocked> {
    use Compatibility::*;
    if [c.video, c.audio, c.container, c.display, c.bandwidth].contains(&Unknown)
        || c.subtitle == SubtitleMode::Unknown
    {
        return Err(Blocked::UnknownCapabilities);
    }
    if c.display == Incompatible || c.bandwidth == Incompatible {
        return Err(Blocked::OutputProfileUnqualified);
    }
    let video = c.video == Incompatible || c.subtitle == SubtitleMode::RequiresBurnIn;
    let audio = c.audio == Incompatible;
    let sub = c.subtitle == SubtitleMode::Convertible;
    let remux = c.container == Incompatible || video || audio || sub;
    if video && !c.can_encode_video {
        return Err(Blocked::VideoEncoderUnavailable);
    }
    if audio && !c.can_encode_audio {
        return Err(Blocked::AudioEncoderUnavailable);
    }
    if sub && !c.can_convert_subtitles {
        return Err(Blocked::SubtitleConverterUnavailable);
    }
    if remux && !c.can_remux {
        return Err(Blocked::RemuxUnavailable);
    }
    let mut reasons = Vec::new();
    if c.video == Incompatible {
        reasons.push(Reason::VideoIncompatible);
    }
    if audio {
        reasons.push(Reason::AudioIncompatible);
    }
    if c.container == Incompatible {
        reasons.push(Reason::ContainerIncompatible);
    }
    if sub {
        reasons.push(Reason::SubtitleConversion);
    }
    if c.subtitle == SubtitleMode::RequiresBurnIn {
        reasons.push(Reason::SubtitleBurnIn);
    }
    let mode = if video {
        Mode::AdaptiveVideo
    } else if audio || sub {
        Mode::SelectiveTranscode
    } else if remux {
        Mode::Remux
    } else {
        Mode::DirectPlay
    };
    Ok(Plan {
        mode,
        video: if video {
            TrackAction::Convert
        } else {
            TrackAction::Preserve
        },
        audio: if audio {
            TrackAction::Convert
        } else {
            TrackAction::Preserve
        },
        subtitle: match c.subtitle {
            SubtitleMode::None => TrackAction::None,
            SubtitleMode::ClientRendered => TrackAction::Preserve,
            SubtitleMode::Convertible => TrackAction::Convert,
            SubtitleMode::RequiresBurnIn => TrackAction::BurnIn,
            SubtitleMode::Unknown => return Err(Blocked::UnknownCapabilities),
        },
        reasons,
    })
}

pub fn synthetic_capabilities() -> Capabilities {
    Capabilities {
        video: Compatibility::Compatible,
        audio: Compatibility::Compatible,
        container: Compatibility::Compatible,
        display: Compatibility::Compatible,
        bandwidth: Compatibility::Compatible,
        subtitle: SubtitleMode::ClientRendered,
        can_encode_video: true,
        can_encode_audio: true,
        can_remux: true,
        can_convert_subtitles: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn direct() {
        let p = negotiate(synthetic_capabilities()).unwrap();
        assert_eq!(p.mode, Mode::DirectPlay);
        assert!(p.reasons.is_empty());
    }
    #[test]
    fn audio_only_preserves_video() {
        let mut c = synthetic_capabilities();
        c.audio = Compatibility::Incompatible;
        let p = negotiate(c).unwrap();
        assert_eq!(p.mode, Mode::SelectiveTranscode);
        assert_eq!(p.video, TrackAction::Preserve);
        assert_eq!(p.audio, TrackAction::Convert);
        assert_eq!(p.reasons, vec![Reason::AudioIncompatible]);
    }
    #[test]
    fn remux_preserves_tracks() {
        let mut c = synthetic_capabilities();
        c.container = Compatibility::Incompatible;
        let p = negotiate(c).unwrap();
        assert_eq!(
            (p.mode, p.video, p.audio),
            (Mode::Remux, TrackAction::Preserve, TrackAction::Preserve)
        );
    }
    #[test]
    fn subtitle_conversion_preserves_video() {
        let mut c = synthetic_capabilities();
        c.subtitle = SubtitleMode::Convertible;
        let p = negotiate(c).unwrap();
        assert_eq!(
            (p.mode, p.video, p.subtitle),
            (
                Mode::SelectiveTranscode,
                TrackAction::Preserve,
                TrackAction::Convert
            )
        );
    }
    #[test]
    fn burn_in_requires_video() {
        let mut c = synthetic_capabilities();
        c.subtitle = SubtitleMode::RequiresBurnIn;
        let p = negotiate(c).unwrap();
        assert_eq!(
            (p.mode, p.video, p.subtitle),
            (
                Mode::AdaptiveVideo,
                TrackAction::Convert,
                TrackAction::BurnIn
            )
        );
        c.can_encode_video = false;
        assert_eq!(negotiate(c), Err(Blocked::VideoEncoderUnavailable));
    }
    #[test]
    fn missing_audio_encoder_blocks() {
        let mut c = synthetic_capabilities();
        c.audio = Compatibility::Incompatible;
        c.can_encode_audio = false;
        assert_eq!(negotiate(c), Err(Blocked::AudioEncoderUnavailable));
    }
    #[test]
    fn missing_mux_blocks() {
        let mut c = synthetic_capabilities();
        c.container = Compatibility::Incompatible;
        c.can_remux = false;
        assert_eq!(negotiate(c), Err(Blocked::RemuxUnavailable));
    }
    #[test]
    fn missing_subtitle_converter_blocks() {
        let mut c = synthetic_capabilities();
        c.subtitle = SubtitleMode::Convertible;
        c.can_convert_subtitles = false;
        assert_eq!(negotiate(c), Err(Blocked::SubtitleConverterUnavailable));
    }
    #[test]
    fn unknown_is_not_assumed_compatible() {
        let mut c = synthetic_capabilities();
        c.video = Compatibility::Unknown;
        assert_eq!(negotiate(c), Err(Blocked::UnknownCapabilities));
    }
    #[test]
    fn hdr_or_bandwidth_needs_qualified_profile() {
        let mut c = synthetic_capabilities();
        c.display = Compatibility::Incompatible;
        assert_eq!(negotiate(c), Err(Blocked::OutputProfileUnqualified));
        c.display = Compatibility::Compatible;
        c.bandwidth = Compatibility::Incompatible;
        assert_eq!(negotiate(c), Err(Blocked::OutputProfileUnqualified));
    }
    #[test]
    fn video_conversion_when_available() {
        let mut c = synthetic_capabilities();
        c.video = Compatibility::Incompatible;
        let p = negotiate(c).unwrap();
        assert_eq!(p.mode, Mode::AdaptiveVideo);
        assert_eq!(p.audio, TrackAction::Preserve);
    }
}
