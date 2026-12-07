# Native APAC fixtures

All audio here is synthetic. Normal tests read the committed bytes.

| Files | Source and expected valid audio |
| --- | --- |
| `stereo.caf`, `stereo.m4a` | The same nine SQ packets with CAC, at 48 kHz. The first 2,048 frames are encoder delay and the final 69 are padding, leaving 7,099 frames. |
| `stereo-f32.wav` | Independent `mapac decode-sq stereo.caf -o stereo-f32.wav` export. The normalized, interleaved little-endian f64 SHA-256 is `8879e3f5ec3a0dfdbfe9943ef9a6d32c038e63507df6bc9a5a883d5357afe5e5`. |
| `stereo-fast-f32.wav` | Independent `mapac decode-sq stereo.caf --fast --threads 1` Float32 export. Normalized f64 SHA-256 is `6e51471f91cbc14558164c427b5b9f7b3ae2c12c196361016a446505befce11d`. |
| `hoa1.caf`, `surround-22-2.mp4` | Four ACN coefficients at 44.1 kHz and 24 discrete channels at 48 kHz respectively. Each contains the upstream first packet and three continuations, with 35 priming and 17 padding frames. |
| `hoa-partial-3.caf` | Three ACN coefficients at 48 kHz, using the cookie and packet from the three-coefficient boundary in upstream `data/hoa-partial-state-v1.json`. All 1,024 frames are valid. |
| `hoa4.caf`, `limits/hoa5.caf`, `limits/hoa8.m4a` | Single-packet HOA boundary vectors with 25, 36 and 81 coefficients. The last two exercise the Symphonia plane limit and the product analysis limit. |
| `limits/active-bwe2.caf` | Active BWE2 in one stereo packet, from the upstream `bwe2_vectors.source_case()`, with the `spectrum_vectors.cookie(48000)` configuration. |

The stereo input comprised 7,099 signed 16-bit frames. For zero-based frame
`i`, the left and right samples are the nearest integers to
`11000 * sin(2πi / 109)` and `7000 * sin(2πi / 71)`. macOS 27.2.1
`afconvert -f caff -d apac -l Stereo -b 256000` encoded the WAV. The CAF
retains the description, layout, cookie, packet table and audio chunks.
The M4A was remuxed from these same packets with the upstream
`scripts/mp4_vectors.py` writer (variant 1).

The spatial cookies and packets come from the upstream MIT-licensed
`data/hoa-orders-state-v1.json`, `data/layout-state-fixtures-v1.json` and
`data/hoa-expanded-orders-state-v1.json`. Spatial PCM fingerprints in the codec
tests were taken from standalone `mapac` Float32 CAF exports in source order,
widening each sample to little-endian f64 before hashing. The original frozen exports used the
[pinned MacinDecode commit](https://github.com/SakuzyPeng/MacinDecode-APAC-Core/tree/bd3896677620edce48de2b889f263dcb294079fc) with CAC enabled.
The fast stereo WAV and the fast 22.2 CAF fingerprint were obtained with CAC enabled and a single thread at [the fast decoder revision](https://github.com/SakuzyPeng/MacinDecode-APAC-Core/tree/6902f2d28c46fc9d3294b127713657752fdb79e2).
