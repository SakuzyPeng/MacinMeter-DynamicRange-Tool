[English](SUPPORTED_FORMATS.md) | [中文](SUPPORTED_FORMATS_CN.md)

# Stable audio formats

MacinMeter intentionally exposes a small, correctness-first decoder surface.
Availability here describes the current stable development surface; released
version records remain historical. Reference-analysis evidence is documented
separately from decoder support.

| Container | Accepted codec | PCM delivered to analysis |
|---|---|---|
| RIFF/WAVE, classic or accepted WAVE_FORMAT_EXTENSIBLE | 8/16/24/32-bit linear integer PCM | finite interleaved `f64` |
| RIFF/WAVE, classic or accepted WAVE_FORMAT_EXTENSIBLE | IEEE 32/64-bit float PCM | finite interleaved `f64` |
| FLAC | FLAC | finite interleaved `f64` |
| AIFF | 8/16/24/32-bit linear integer PCM | finite interleaved `f64` |
| non-fragmented ISO BMFF (`.m4a` / `.mp4`) | ALAC compatible version 0, 16/24-bit, 1–8 channels | finite interleaved `f64` |
| CAF v1 or unfragmented, single-audio-track ISO BMFF | APAC SQ with CAC, up to 26 decoded channels | native Float32 widened exactly to interleaved `f64` |

The fixed x64 1.0.8 reference core also consumes `f64`. Moving the product PCM
path to `f64` closed the two source-f64 differences exposed by the current
safe-master corpus, whose comparable core fields now match at 39/39 track DR
and 62/62 channel DR tokens. This does not establish bit-identical decoder
normalization for every host, container, runtime boundary, or input.

The decoder probes file contents with no extension hint. Extensions
`.wav`, `.wave`, `.flac`, `.aif`, `.aiff`, `.caf`, `.m4a`, and `.mp4` are used only to
discover files inside directories. An explicitly supplied file may have any
extension if its content is supported.

The committed
[`native-pcm-v1`](../tests/fixtures/native-pcm-v1/README.md) product corpus
locks every declared PCM bit depth to an independent raw-bit normalization
oracle. Its FLAC case is stereo and multi-block, and AIFF/FLAC also pass the
shared Rust API and CLI report boundary. These are product contract fixtures,
not reference-plugin goldens.

Classic integer PCM accepts a 16-byte `fmt` chunk, an 18-byte chunk with
`cbSize=0`, or the observed 40-byte spelling whose entire 24-byte tail is zero.
The last form carries no interpreted extension semantics and decodes bit-for-bit
like its compact twin; any nonzero tail remains unsupported. Classic IEEE-float
keeps the 16/18-byte forms. The current Symphonia WAV representation accepts
1–26 channels on both classic and Extensible paths. RF64 and BW64 signatures are
recognized explicitly but remain unavailable rather than being mislabeled as
unknown content.

The separate
[`native-pcm-extensible-v1`](../tests/fixtures/native-pcm-extensible-v1/README.md)
corpus pairs every accepted Extensible shape with a classic WAV carrying the
same PCM. Extensible input requires an exact 40-byte `fmt` chunk, `cbSize=22`,
the complete PCM or IEEE-float sub-format GUID, and valid bits equal to the
container width. A zero channel mask is accepted as unspecified/direct-out; a
nonzero mask must use only the standard low 18 speaker bits and its population
must match the channel count. The stable Extensible route accepts 1–26
channels and keeps reported channel layout `unknown`.

The committed [`native-alac-v1`](../tests/fixtures/native-alac-v1/README.md)
corpus pairs every stable ALAC sample with a WAV carrying bit-identical PCM.
The ISO BMFF route requires one unfragmented audio-only track, one `alac`
sample entry, ALAC compatible version 0, a 4096-frame cookie, 16- or 24-bit
samples, 1–8 channels, standard channel geometry, and consistent `mdhd`,
`stts`, and `stsz` declarations. `moov` may precede or follow `mdat`; ordinary
metadata and `free` boxes are accepted. An edit list may be absent or contain
one identity mapping. Reported channel layout remains `unknown`.

APAC uses the in-process MacinDecode packet decoder. CAF requires the APAC
description, cookie and packet table. MP4 requires an `apac` sample entry,
a `dapa` cookie and a consistent edit mapping. A final APAC `mdat` may extend
to EOF when `moov` precedes it. Both containers measure the valid frames
after encoder delay and before trailing padding. Every packet is validated and committed in input order, including packets wholly outside that interval. Source bit depth is
reported as `null` for this lossy codec. Active BWE2 and LRVQ are unsupported.

Discrete layouts use MacinDecode's approximate Float32 fast decoder. Up to eight
workers prepare packets under the shared application budget. Changing worker
counts preserves PCM exactly. Earlier releases used the frozen decoder, so their
sample values and detailed measurements can differ slightly. HOA and composite
streams retain frozen serial decoding.

Reports preserve the validated output layout in decoder order, including LFE2 and LFE3 at channels 4 and 10 in 22.2 and ACN indices for ambisonic streams. HOA reports measure the decoded coefficients before speaker rendering. The
Symphonia PCM buffer can carry 26 planes, so full-sphere HOA fits through order
4 (25 coefficients). The [APAC fixtures](../tests/fixtures/native-apac-v1/README.md)
document the PCM and frame-count checks.

## Deliberately unavailable

The following routes are not built into the current stable surface:

- RF64/BW64, padded or unspecified-valid-bit WAVE_FORMAT_EXTENSIBLE, WAV streams
  above 26 channels, reserved channel-mask bits, AIFC, compressed WAV variants,
  and unsupported codecs in otherwise recognized containers;
- AAC (including AAC in M4A/MP4), MP1/MP2/MP3, Vorbis, Opus, AC-3, E-AC-3,
  DTS, and DSD;
- fragmented MP4, MP4 with video or extra tracks, multiple audio tracks,
  cropped ALAC edit lists, ALAC 20/32-bit or non-version-0 streams, nonstandard
  ALAC layouts, raw/CAF ALAC, Ogg, Matroska/WebM, DSF, and DFF containers;
- FFmpeg fallback or external decoder processes;
- resampling, gain, filters, edge trimming, and silence preprocessing.

Parallelism is an execution policy, not a codec capability. Bounded packet-,
file-, and window-level parallelism are allowed, and no parallel path becomes a
stable feature until it has independently been shown not to change a result.
In 0.3.0 the ALAC route and provably bounded FLAC streams decode with
packet workers, decoding overlaps analysis on an unspent permit, and batch
items run across file lanes, all from one application-owned plan; window-level
parallelism is not implemented. Which path runs is decided per route from that
plan, so it does not broaden the format matrix above, add public thread
controls, or change any report.

The stable AIFF route also requires a finite, positive, exactly integral
80-bit sample rate representable as `u32`, an exact 18-byte COMM chunk, plus
zero SSND offset and block-size fields. The stable FLAC route requires a
nonzero STREAMINFO total sample count: without it the end-of-stream frame
check is inert, and a stream whose MD5 signature is also absent could lose
whole tail frames undetectably. Unsupported container variants are rejected
rather than silently rounded or inherited from backend behavior.

Recognized but unavailable content returns the stable
`unsupported_format` error code. Detectable malformed content within a
supported format returns a probe or decode error; it is never converted to an
empty or partial successful report. Physical EOF can only be checked against
declared frame counts or codec integrity evidence: when an input omits both,
the decoder does not claim that every frame-boundary tail truncation is
detectable.

## Decoder contract

Each opened source has immutable PCM stream information. `read_block` returns
only a non-empty, finite, frame-aligned block, sticky EOF, or a structured
error. Empty waits and decoder failures are not reported as EOF. Expected and
decoded frame counts are tracked separately, and the stable route fails rather
than silently skipping a damaged packet.

Product analysis accepts at most 64 PCM channels. This is a resource contract,
not a claim that every current container/backend can represent 64 channels;
format-specific limits may be lower. A source declaring more than 64 channels
is rejected during probing with `unsupported_format`, before decoder creation.

Channel layout is never inferred from channel count. If the backend cannot
establish a trustworthy layout, the report uses `unknown`. Analysis produces
one `track` aggregate and, following the recorded numeric rule, includes LFE
rather than producing a separate `without_lfe` result.
Silent channels visibly remain `silent` and contribute DR0; only insufficient
data is excluded. If no channel can contribute, aggregate DR values are
explicit `null`.

Reports add warnings without changing the fixed numeric result when a nonempty
stream is shorter than one complete analysis window, for streams with more
than two channels whose layout is unknown and may include LFE, or when silent channels contribute DR0 to the track
aggregate.
