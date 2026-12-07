//! Symphonia demuxer and stateful packet decoder for the MacinDecode APAC core.
use std::io::{self, Read, Seek, SeekFrom};

use apac_container::{Media, PacketCursor, Source};
use symphonia::core::{
    audio::{AsAudioBufferRef, AudioBuffer, AudioBufferRef, Channels, Signal, SignalSpec},
    codecs::{
        CodecDescriptor, CodecParameters, CodecType, Decoder, DecoderOptions, FinalizeResult,
        decl_codec_type,
    },
    errors::{
        Error, Result, SeekErrorKind, decode_error, end_of_stream_error, seek_error,
        unsupported_error,
    },
    formats::{Cue, FormatOptions, FormatReader, Packet, SeekMode, SeekTo, SeekedTo, Track},
    io::{MediaSource, MediaSourceStream},
    meta::{Metadata, MetadataLog},
    support_codec,
};

pub(crate) const APAC: CodecType = decl_codec_type(b"apac");
pub(super) const PACKET_FRAMES: u64 = 1024;

/// Preserve the APAC diagnostic without exposing a physical short read as the
/// UnexpectedEof sentinel Symphonia reserves for a successfully exhausted track.
fn invalid_data(error: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> Error {
    Error::IoError(io::Error::new(io::ErrorKind::InvalidData, error))
}

struct Input(MediaSourceStream);

impl Read for Input {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }
}

impl Seek for Input {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.0.seek(pos)
    }
}

impl Source for Input {
    fn length(&mut self) -> io::Result<u64> {
        self.0
            .byte_len()
            .ok_or_else(|| io::Error::other("missing APAC file length"))
    }
}

pub(crate) struct ApacFormat {
    media: Media<Input>,
    cursor: PacketCursor,
    tracks: [Track; 1],
    metadata: MetadataLog,
}

impl ApacFormat {
    pub(crate) fn fast_decoder(&self) -> Result<Option<apac_core::FastDecoder>> {
        let track = self.media.track();
        if track.config.has_hoa_component() || track.config.is_composite() {
            return Ok(None);
        }
        let decoder = apac_core::FastDecoder::new(&track.config).map_err(invalid_data)?;
        let info = decoder.info();
        if info.channel_count != track.channels
            || info.sample_rate_hz != track.sample_rate as u64
            || u64::from(info.frame_samples) != PACKET_FRAMES
        {
            return decode_error("APAC fast decoder geometry disagrees with the container");
        }
        Ok(Some(decoder))
    }

    pub(crate) fn channel_layout(&self) -> macinmeter_domain::ChannelLayout {
        let track = self.media.track();
        output_layout(&track.layout, track.channels)
    }

    pub(crate) fn ambisonic_warning(&self) -> Option<String> {
        let layout = &self.media.track().layout;
        // Even partial HOA layouts have an ambisonic channel ordering.
        layout.ambisonic_channel_order.as_ref()?;
        let order = layout
            .ambisonic_order
            .map(|n| format!(" order-{n}"))
            .unwrap_or_default();
        Some(format!(
            "APAC{order} ambisonic DR measures the decoded coefficients in stream order before speaker rendering"
        ))
    }
}

// MacinDecode validates the cookie and exposes the *output* layout, including
// the routed channel descriptions for composite streams. Tagged layouts use
// the Core Audio label order recorded in its hoa-source-layout-format-v1 table.
fn output_layout(
    layout: &apac_core::ChannelLayout,
    channels: u32,
) -> macinmeter_domain::ChannelLayout {
    use macinmeter_domain::{ChannelLayout, ChannelRole};
    if layout.ambisonic_channel_order.as_deref() == Some("ACN") {
        return ChannelLayout::Known {
            positions: (0..channels)
                .map(|n| ChannelRole::AmbisonicAcn(n as u16))
                .collect(),
        };
    }
    let positions: Option<Vec<_>> =
        if layout.tag == 0 && layout.descriptions.len() == channels as usize {
            layout
                .descriptions
                .iter()
                .map(|d| core_audio_role(d.label))
                .collect()
        } else {
            let ids: &[u32] = match (layout.tag >> 16, layout.tag & 0xffff) {
                (100, 1) => &[42],
                (101, 2) => &[1, 2],
                (121, 6) => &[1, 2, 3, 4, 5, 6],
                (128, 8) => &[1, 2, 3, 4, 5, 6, 33, 34],
                (192, 12) => &[1, 2, 3, 4, 5, 6, 33, 34, 13, 15, 52, 54],
                (193, 16) => &[1, 2, 3, 4, 5, 6, 33, 34, 35, 36, 13, 15, 49, 51, 52, 54],
                (204, 24) => &[
                    35, 36, 3, 37, 33, 34, 1, 2, 9, 62, 55, 56, 13, 15, 14, 12, 52, 54, 49, 51, 53,
                    59, 57, 58,
                ],
                _ => return ChannelLayout::Unknown,
            };
            ids.iter().copied().map(core_audio_role).collect()
        };
    positions
        .filter(|p| p.len() == channels as usize)
        .map_or(ChannelLayout::Unknown, |positions| ChannelLayout::Known {
            positions,
        })
}

fn core_audio_role(id: u32) -> Option<macinmeter_domain::ChannelRole> {
    use macinmeter_domain::ChannelRole::*;
    Some(match id {
        1 => FrontLeft,
        2 => FrontRight,
        3 => FrontCenter,
        4 => Lfe,
        5 => LeftSurround,
        6 => RightSurround,
        9 => BackCenter,
        12 => TopCenter,
        13 => TopFrontLeft,
        14 => TopFrontCenter,
        15 => TopFrontRight,
        33 => BackLeft,
        34 => BackRight,
        35 => WideLeft,
        36 => WideRight,
        37 => Lfe2,
        42 => Mono,
        49 => TopMiddleLeft,
        51 => TopMiddleRight,
        52 => TopRearLeft,
        53 => TopRearCenter,
        54 => TopRearRight,
        55 => SideLeft,
        56 => SideRight,
        57 => BottomLeft,
        58 => BottomRight,
        59 => BottomCenter,
        62 => Lfe3,
        _ if matches!(id >> 16, 2 | 3) => AmbisonicAcn(id as u16),
        _ => return None,
    })
}

impl FormatReader for ApacFormat {
    fn try_new(input: MediaSourceStream, _: &FormatOptions) -> Result<Self> {
        let media = Media::open(Input(input)).map_err(|error| {
            if error.message.starts_with("unsupported ") || error.operation == "SQ decoder" {
                Error::IoError(io::Error::new(io::ErrorKind::Unsupported, error))
            } else {
                invalid_data(error)
            }
        })?;
        let track = media.track();
        if track.channels > u32::from(macinmeter_domain::MAX_ANALYSIS_CHANNELS) {
            return unsupported_error("APAC exceeds the 64-channel analysis limit");
        }
        if track.channels == 0 {
            return decode_error("APAC declares zero channels");
        }
        if track.channels as usize > Channels::all().count() {
            return unsupported_error("APAC channel count exceeds Symphonia's 26 PCM planes");
        }
        // The low bits count PCM planes only. They are never reported as APAC
        // speaker assignments. The decoder preserves the order of the cookie.
        let planes = Channels::from_bits_truncate(u32::MAX >> (u32::BITS - track.channels));
        let mut params = CodecParameters::new();
        params
            .for_codec(APAC)
            .with_channels(planes)
            .with_sample_rate(track.sample_rate as u32)
            .with_n_frames(u64::try_from(track.table.valid_frames).map_err(invalid_data)?)
            .with_max_frames_per_packet(PACKET_FRAMES)
            .with_extra_data(track.cookie.clone().into_boxed_slice());
        Ok(Self {
            cursor: media.start(),
            media,
            tracks: [Track::new(0, params)],
            metadata: MetadataLog::default(),
        })
    }

    fn next_packet(&mut self) -> Result<Packet> {
        let mut bytes = Vec::new();
        let Some(index) = self
            .media
            .read_packet(&mut self.cursor, &mut bytes)
            .map_err(invalid_data)?
        else {
            return end_of_stream_error();
        };
        let table = self.media.track().table;
        // Media validates the signed timeline and bounded packet size. Even
        // packets entirely inside encoder delay or padding must decode.
        let raw = index
            .checked_mul(PACKET_FRAMES)
            .ok_or(Error::DecodeError("APAC packet timestamp overflow"))?;
        let end = raw
            .checked_add(PACKET_FRAMES)
            .ok_or(Error::DecodeError("APAC packet end overflow"))?;
        let valid_start = table.priming_frames as u64;
        let valid_end = valid_start + table.valid_frames as u64;
        let trim_start = valid_start.saturating_sub(raw).min(PACKET_FRAMES);
        let trim_end = end
            .saturating_sub(valid_end)
            .min(PACKET_FRAMES - trim_start);
        Ok(Packet::new_trimmed_from_boxed_slice(
            0,
            raw.saturating_sub(valid_start),
            PACKET_FRAMES - trim_start - trim_end,
            trim_start as u32,
            trim_end as u32,
            bytes.into_boxed_slice(),
        ))
    }

    fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    fn cues(&self) -> &[Cue] {
        &[]
    }

    fn metadata(&mut self) -> Metadata<'_> {
        self.metadata.metadata()
    }

    fn seek(&mut self, _: SeekMode, _: SeekTo) -> Result<SeekedTo> {
        seek_error(SeekErrorKind::Unseekable)
    }

    fn into_inner(self: Box<Self>) -> MediaSourceStream {
        self.media.into_inner().0
    }
}

pub(crate) struct ApacDecoder {
    core: apac_core::Decoder,
    params: CodecParameters,
    interleaved: Vec<f32>,
    output: AudioBuffer<f32>,
}

impl Decoder for ApacDecoder {
    fn try_new(params: &CodecParameters, _: &DecoderOptions) -> Result<Self> {
        let cookie = params
            .extra_data
            .as_deref()
            .ok_or(Error::DecodeError("missing APAC cookie"))?;
        let channels = params
            .channels
            .ok_or(Error::DecodeError("missing APAC channels"))?;
        let rate = params
            .sample_rate
            .ok_or(Error::DecodeError("missing APAC sample rate"))?;
        let core = apac_core::Decoder::from_cookie(cookie).map_err(invalid_data)?;
        let info = core.info();
        if channels.count() != info.channel_count as usize
            || u64::from(rate) != info.sample_rate_hz
            || u64::from(info.frame_samples) != PACKET_FRAMES
        {
            return decode_error("APAC decoder geometry disagrees with the container");
        }
        Ok(Self {
            core,
            params: params.clone(),
            interleaved: vec![0.0; PACKET_FRAMES as usize * channels.count()],
            output: AudioBuffer::new(PACKET_FRAMES, SignalSpec::new(rate, channels)),
        })
    }

    fn supported_codecs() -> &'static [CodecDescriptor] {
        &[support_codec!(
            APAC,
            "apac",
            "Apple Positional Audio Codec (MacinDecode)"
        )]
    }

    fn reset(&mut self) {
        self.core.reset();
        self.output.clear();
    }

    fn codec_params(&self) -> &CodecParameters {
        &self.params
    }

    fn decode(&mut self, packet: &Packet) -> Result<AudioBufferRef<'_>> {
        self.output.clear();
        let first = packet.trim_start as usize;
        let last = (PACKET_FRAMES as usize)
            .checked_sub(packet.trim_end as usize)
            .filter(|&last| first <= last)
            .ok_or(Error::DecodeError("invalid APAC packet trims"))?;
        self.core
            .decode(packet.buf(), &mut self.interleaved)
            .map_err(packet_error)?;
        let channels = self.output.spec().channels.count();
        self.output.render_reserved(Some(last - first));
        for channel in 0..channels {
            let plane = self.output.chan_mut(channel);
            for (sample, frame) in plane
                .iter_mut()
                .zip(self.interleaved[first * channels..last * channels].chunks_exact(channels))
            {
                *sample = frame[channel];
            }
        }
        Ok(self.last_decoded())
    }

    fn finalize(&mut self) -> FinalizeResult {
        FinalizeResult::default()
    }

    fn last_decoded(&self) -> AudioBufferRef<'_> {
        self.output.as_audio_buffer_ref()
    }
}

pub(super) fn packet_error(error: apac_core::error::DecodeError) -> Error {
    if error.message.starts_with("bwe2-unavailable")
        || error.message.starts_with("unsupported frame: lrvq")
        || error.message.starts_with("lrvq-unsupported")
    {
        Error::IoError(io::Error::new(io::ErrorKind::Unsupported, error))
    } else {
        invalid_data(error)
    }
}
