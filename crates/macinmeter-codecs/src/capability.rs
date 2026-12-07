//! The single Rust source of truth for native decode capabilities.
//!
//! Discovery, the application capability query, the Tauri picker, and the
//! product capability snapshot tests all consume this catalog. Container and
//! codec identifiers are stable strings so `planned` routes can be described
//! without growing the report enums; for `stable` routes they must
//! equal the serde identifiers of the corresponding domain enums, which a
//! product test enforces.

/// Stability status of one native container/codec route.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityStatus {
    /// Named as a future evaluation candidate; not decodable today.
    Planned,
    /// Decodable behind explicit opt-in, without a stable support claim.
    Experimental,
    /// Part of the declared, evidence-backed native matrix.
    Stable,
    /// Recognized but deliberately rejected.
    Unavailable,
}

impl CapabilityStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::Experimental => "experimental",
            Self::Stable => "stable",
            Self::Unavailable => "unavailable",
        }
    }
}

/// One native decode route in the capability catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativeRouteCapability {
    pub container: &'static str,
    pub codec: &'static str,
    pub status: CapabilityStatus,
    pub backend: &'static str,
    /// Lowercase extensions the discovery layer may use to find inputs.
    /// Extensions are never trusted during probing.
    pub discovery_extensions: &'static [&'static str],
    /// Key limitations a caller must know before relying on the route.
    pub limitations: &'static [&'static str],
}

use crate::error::{APAC_BACKEND, BACKEND};
const MAX_CHANNELS_LIMIT: &str = "analysis supports at most 64 channels";
const APAC_DECODER_LIMITS: &str = "MacinDecode APAC SQ with CAC, fast Float32 for discrete channels and frozen decoding for HOA/composite streams, up to 26 PCM planes in cookie order; active BWE2 and LRVQ are unsupported";

/// The full native capability catalog, stable routes first.
///
/// `planned` entries record the ADR-0003 §9 evaluation order only; they never
/// enter default discovery and are not a support commitment.
pub const NATIVE_CAPABILITY_CATALOG: &[NativeRouteCapability] = &[
    NativeRouteCapability {
        container: "wave",
        codec: "pcm_integer",
        status: CapabilityStatus::Stable,
        backend: BACKEND,
        discovery_extensions: &["wav", "wave"],
        limitations: &[
            "classic RIFF format tag 1 with a 16/18-byte fmt chunk or a 40-byte fmt chunk whose 24-byte tail is all zero, or exact WAVE_FORMAT_EXTENSIBLE PCM GUID",
            "8/16/24/32-bit linear PCM; Extensible valid bits must equal container bits",
            "Symphonia WAV accepts 1-26 channels; nonzero Extensible masks use the low 18 speaker bits and match the channel count",
            MAX_CHANNELS_LIMIT,
        ],
    },
    NativeRouteCapability {
        container: "wave",
        codec: "pcm_float",
        status: CapabilityStatus::Stable,
        backend: BACKEND,
        discovery_extensions: &["wav", "wave"],
        limitations: &[
            "classic RIFF format tag 3 or exact WAVE_FORMAT_EXTENSIBLE IEEE-float GUID",
            "IEEE float32/float64 PCM; Extensible valid bits must equal container bits",
            "Symphonia WAV accepts 1-26 channels; nonzero Extensible masks use the low 18 speaker bits and match the channel count",
            MAX_CHANNELS_LIMIT,
        ],
    },
    NativeRouteCapability {
        container: "flac",
        codec: "flac",
        status: CapabilityStatus::Stable,
        backend: BACKEND,
        discovery_extensions: &["flac"],
        limitations: &[
            "native FLAC container only; Ogg FLAC is not probed",
            "STREAMINFO must declare a nonzero total sample count",
            MAX_CHANNELS_LIMIT,
        ],
    },
    NativeRouteCapability {
        container: "aiff",
        codec: "pcm_integer",
        status: CapabilityStatus::Stable,
        backend: BACKEND,
        discovery_extensions: &["aif", "aiff"],
        limitations: &[
            "exactly 18-byte COMM and zero SSND offset/block size",
            "finite positive integral sample rates representable as u32",
            "8/16/24/32-bit big-endian linear PCM",
            MAX_CHANNELS_LIMIT,
        ],
    },
    NativeRouteCapability {
        container: "mp4",
        codec: "alac",
        status: CapabilityStatus::Stable,
        backend: BACKEND,
        discovery_extensions: &["m4a", "mp4"],
        limitations: &[
            "unfragmented ISO BMFF with one audio-only ALAC track",
            "ALAC compatible version 0; 16-bit or 24-bit source PCM",
            "1-8 channels using the standard ALAC layouts; reported layout remains unknown",
            "no trimming edit list; declared sample tables must provide an exact nonzero frame count",
        ],
    },
    NativeRouteCapability {
        container: "mp4",
        codec: "apac",
        status: CapabilityStatus::Stable,
        backend: APAC_BACKEND,
        discovery_extensions: &["m4a", "mp4"],
        limitations: &[
            "unfragmented single-track APAC with a validated edit timeline and dapa configuration",
            APAC_DECODER_LIMITS,
        ],
    },
    NativeRouteCapability {
        container: "caf",
        codec: "apac",
        status: CapabilityStatus::Stable,
        backend: APAC_BACKEND,
        discovery_extensions: &["caf"],
        limitations: &[
            "CAF v1 with an APAC description, matching cookie and packet table",
            APAC_DECODER_LIMITS,
        ],
    },
    NativeRouteCapability {
        container: "aifc",
        codec: "pcm_integer",
        status: CapabilityStatus::Planned,
        backend: BACKEND,
        discovery_extensions: &[],
        limitations: &["deferred after the ADR-0013 ALAC graduation; probe currently rejects AIFC"],
    },
    NativeRouteCapability {
        container: "mpeg",
        codec: "mp3",
        status: CapabilityStatus::Planned,
        backend: BACKEND,
        discovery_extensions: &[],
        limitations: &["ADR-0003 §9 evaluation candidate; not decodable today"],
    },
    NativeRouteCapability {
        container: "ogg",
        codec: "vorbis",
        status: CapabilityStatus::Planned,
        backend: BACKEND,
        discovery_extensions: &[],
        limitations: &["ADR-0003 §9 evaluation candidate; not decodable today"],
    },
    NativeRouteCapability {
        container: "mp4",
        codec: "aac",
        status: CapabilityStatus::Planned,
        backend: BACKEND,
        discovery_extensions: &[],
        limitations: &["ADR-0003 §9 evaluation candidate; not decodable today"],
    },
];

/// Lowercase extensions of stable routes, in catalog order and with
/// duplicates preserved; callers that need a set must deduplicate.
pub fn stable_discovery_extensions() -> impl Iterator<Item = &'static str> {
    NATIVE_CAPABILITY_CATALOG
        .iter()
        .filter(|route| route.status == CapabilityStatus::Stable)
        .flat_map(|route| route.discovery_extensions.iter().copied())
}
