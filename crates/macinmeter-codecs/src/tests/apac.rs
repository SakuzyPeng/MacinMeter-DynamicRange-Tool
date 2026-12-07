use super::*;

fn fixture(name: &str) -> PathBuf {
    fixture_root().join("native-apac-v1").join(name)
}

#[test]
fn both_apac_containers_pass_the_pcm_contract_against_the_float32_export() {
    let (_, expected) = decode_all_samples(&fixture("stereo-fast-f32.wav"));
    for (name, container) in [
        ("stereo.caf", ContainerFormat::Caf),
        ("stereo.m4a", ContainerFormat::Mp4),
    ] {
        assert_pcm_source_contract(PcmSourceContractCase {
            name,
            container,
            wrong_extension: "flac",
            bytes: fs::read(fixture(name)).unwrap(),
            codec: SourceCodec::Apac,
            sample_rate: 48_000,
            channels: 2,
            bits_per_sample: None,
            expected_frames: 7_099,
            expected_samples: expected.clone(),
            normalized_pcm_sha256:
                "6e51471f91cbc14558164c427b5b9f7b3ae2c12c196361016a446505befce11d".into(),
            minimum_data_blocks: 7,
        });
    }
}

#[test]
fn spatial_streams_preserve_all_planes_and_select_their_qualified_engine() {
    use macinmeter_domain::ChannelRole::*;
    let acn = |count| ChannelLayout::Known {
        positions: (0..count).map(AmbisonicAcn).collect(),
    };
    let factory = DecoderFactory::with_application_reservation(worker_reservation(4));
    for (name, channels, frames, layout, digest) in [
        (
            "hoa1.caf",
            4,
            4_044,
            acn(4),
            "0d97b64208c6fcc08a325169a7fd014110c794554ac543c1a743fd178d2e4a6d",
        ),
        (
            "hoa4.caf",
            25,
            1_024,
            acn(25),
            "8a2392bcea68ad5c002d91011017885b7fcdabfe259b62f799639e3b6ab0fc15",
        ),
        (
            "surround-22-2.mp4",
            24,
            4_044,
            ChannelLayout::Known {
                positions: vec![
                    WideLeft,
                    WideRight,
                    FrontCenter,
                    Lfe2,
                    BackLeft,
                    BackRight,
                    FrontLeft,
                    FrontRight,
                    BackCenter,
                    Lfe3,
                    SideLeft,
                    SideRight,
                    TopFrontLeft,
                    TopFrontRight,
                    TopFrontCenter,
                    TopCenter,
                    TopRearLeft,
                    TopRearRight,
                    TopMiddleLeft,
                    TopMiddleRight,
                    TopRearCenter,
                    BottomCenter,
                    BottomLeft,
                    BottomRight,
                ],
            },
            "665fc74933affb70fe93d9796b3eeff5fffa786203a3203c5a85d47cc613b130",
        ),
    ] {
        let (mut opened, execution) = factory.open_with_execution(&fixture(name)).unwrap();
        assert_eq!(
            execution.engine(),
            if name == "surround-22-2.mp4" {
                DecodeEngineKind::ApacPacketWorkers
            } else {
                DecodeEngineKind::Serial
            }
        );
        assert_eq!(execution.max_pcm_block_bytes(), None);
        assert_eq!(opened.source.channels.get(), channels);
        assert_eq!(opened.reader.stream_info().spec.channel_layout, layout);
        for i in 0..channels as usize {
            assert_eq!(layout.is_lfe(i), Some(channels == 24 && matches!(i, 3 | 9)));
        }
        let mut hash = Sha256::new();
        while let ReadOutcome::Data(block) = opened.reader.read_block().unwrap() {
            assert_block_geometry(&block, opened.source.channels);
            for sample in block.samples() {
                hash.update(sample.to_le_bytes());
            }
        }
        assert_eq!(format!("{:x}", hash.finalize()), digest, "{name}");
        assert_eq!(opened.reader.progress().decoded_frames(), frames);
        assert_eq!(opened.reader.read_block().unwrap(), ReadOutcome::Eof);
    }
}

#[test]
fn apac_rejects_excess_channels_before_decoder_creation() {
    for (name, limit) in [
        ("limits/hoa5.caf", "26 PCM planes"),
        ("limits/hoa8.m4a", "64-channel analysis limit"),
    ] {
        let error = expect_open_error(&fixture(name));
        assert_eq!(
            (error.code, error.stage),
            (ErrorCode::UnsupportedFormat, AnalysisStage::Probe)
        );
        assert!(
            error.details.as_deref().unwrap().contains(limit),
            "{error:?}"
        );
    }
    let mut caf = fs::read(fixture("stereo.caf")).unwrap();
    caf[44..48].copy_from_slice(&65_u32.to_be_bytes());
    assert_analysis_channel_limit_error(
        &expect_open_error(TestFile::new("caf", &caf).path()),
        65,
        "macindecode-apac",
    );
}

#[test]
fn rejects_non_apac_caf_and_malformed_apac_configuration_at_probe() {
    let mut caf = fs::read(fixture("stereo.caf")).unwrap();
    caf[28..32].copy_from_slice(b"lpcm");
    // Ordinary LPCM CAFs need neither a packet table nor a magic cookie.
    let other_codec = TestFile::new("m4a", &caf[..52]);
    let error = expect_open_error(other_codec.path());
    assert_eq!(
        (error.code, error.stage),
        (ErrorCode::UnsupportedFormat, AnalysisStage::Probe)
    );
    assert_eq!(error.details.as_deref(), Some("lpcm"));
    for name in ["stereo.caf", "stereo.m4a"] {
        let mut bytes = fs::read(fixture(name)).unwrap();
        let dapa = bytes.windows(4).position(|w| w == b"dapa").unwrap();
        bytes[dapa..dapa + 4].copy_from_slice(b"free");
        let file = TestFile::new("wav", &bytes);
        let error = expect_open_error(file.path());
        assert_eq!(error.backend.as_deref(), Some("macindecode-apac"));
        assert_eq!(
            (error.code, error.stage),
            (ErrorCode::MalformedMedia, AnalysisStage::Probe),
            "{name}"
        );
    }
}

#[test]
fn a_terminal_mp4_mdat_can_extend_to_eof_for_apac() {
    let path = fixture("surround-22-2.mp4");
    let mut bytes = fs::read(&path).unwrap();
    let mdat = bytes.windows(4).position(|w| w == b"mdat").unwrap();
    bytes[mdat - 4..mdat].fill(0);
    let file = TestFile::new("mp4", &bytes);
    assert_eq!(
        decode_all_samples(file.path()).1,
        decode_all_samples(&path).1
    );

    let mut alac = fs::read(alac_fixture_path("alac16-mono-44100.m4a")).unwrap();
    alac.extend_from_slice(b"\0\0\0\0mdat\0");
    let error = expect_open_error(TestFile::new("mp4", &alac).path());
    assert_eq!(
        (error.code, error.stage),
        (ErrorCode::UnsupportedFormat, AnalysisStage::Probe)
    );
}

#[test]
fn compact_mp4_sample_sizes_are_recognized_but_unsupported() {
    let mut bytes = fs::read(fixture("stereo.m4a")).unwrap();
    let tag = bytes.windows(4).position(|w| w == b"stsz").unwrap();
    let count = u32::from_be_bytes(bytes[tag + 12..tag + 16].try_into().unwrap()) as usize;
    let entries = tag + 16;
    let end = entries + 4 * count;
    let compact_end = entries + 2 * count;

    // Preserve the sample sizes and every subsequent box offset. A sibling
    // free box fills the space saved by the 16-bit entries.
    for i in 0..count {
        let old = entries + 4 * i;
        let size = u32::from_be_bytes(bytes[old..old + 4].try_into().unwrap());
        let new = entries + 2 * i;
        bytes[new..new + 2].copy_from_slice(&u16::try_from(size).unwrap().to_be_bytes());
    }
    let box_size = u32::try_from(compact_end - (tag - 4)).unwrap();
    bytes[tag - 4..tag].copy_from_slice(&box_size.to_be_bytes());
    bytes[tag..tag + 4].copy_from_slice(b"stz2");
    bytes[tag + 8..tag + 12].copy_from_slice(&16_u32.to_be_bytes());
    bytes[compact_end..compact_end + 4]
        .copy_from_slice(&((end - compact_end) as u32).to_be_bytes());
    bytes[compact_end + 4..compact_end + 8].copy_from_slice(b"free");
    let file = TestFile::new("m4a", &bytes);
    let error = expect_open_error(file.path());
    assert_eq!(error.backend.as_deref(), Some("macindecode-apac"));
    assert_eq!(
        (error.code, error.stage),
        (ErrorCode::UnsupportedFormat, AnalysisStage::Probe)
    );
    assert!(error.message.contains("stz2"));
}

#[test]
fn an_invalid_late_mp4_sample_extent_cannot_end_the_track_successfully() {
    let mut bytes = fs::read(fixture("stereo.m4a")).unwrap();
    let stsz = bytes.windows(4).position(|w| w == b"stsz").unwrap();
    assert_eq!(&bytes[stsz + 8..stsz + 12], &[0; 4]);
    let count = u32::from_be_bytes(bytes[stsz + 12..stsz + 16].try_into().unwrap()) as usize;
    let last = stsz + 16 + (count - 1) * 4;
    bytes[last..last + 4].copy_from_slice(&1_000_000_u32.to_be_bytes());
    let file = TestFile::new("m4a", &bytes);
    for width in [1, 2, 8] {
        let mut reader = DecoderFactory::with_application_reservation(worker_reservation(width))
            .open(file.path())
            .unwrap()
            .reader;
        let error = loop {
            match reader.read_block() {
                Ok(ReadOutcome::Data(_)) => {}
                Ok(ReadOutcome::Eof) => panic!("invalid MP4 sample extent produced EOF"),
                Err(e) => break e,
            }
        };
        assert_eq!(
            (error.code, error.stage),
            (ErrorCode::DecodeFailed, AnalysisStage::Decode)
        );
        assert_eq!(reader.progress().decoded_frames(), 6144);
        assert_eq!(reader.read_block().unwrap_err(), error);
    }
}

#[test]
fn an_active_bwe2_packet_returns_an_explicit_terminal_error() {
    for width in [1, 8] {
        let mut reader = DecoderFactory::with_application_reservation(worker_reservation(width))
            .open(&fixture("limits/active-bwe2.caf"))
            .unwrap()
            .reader;
        let error = reader.read_block().unwrap_err();
        assert_eq!(
            (error.code, error.stage),
            (ErrorCode::UnsupportedFormat, AnalysisStage::Decode)
        );
        assert_eq!(error.backend.as_deref(), Some("macindecode-apac"));
        assert!(error.message.contains("bwe2-unavailable"));
        assert_eq!(reader.read_block().unwrap_err(), error);
        assert!(!reader.progress().is_eof());
    }
}

#[test]
fn cancellation_interrupts_consecutive_priming_and_padding_packets() {
    for priming in [0_i32, 3072] {
        let mut bytes = fs::read(fixture("hoa1.caf")).unwrap();
        let pakt = bytes.windows(4).position(|w| w == b"pakt").unwrap() + 12;
        // One valid packet and three fully trimmed packets at either end.
        bytes[pakt + 8..pakt + 16].copy_from_slice(&1024_i64.to_be_bytes());
        bytes[pakt + 16..pakt + 20].copy_from_slice(&priming.to_be_bytes());
        bytes[pakt + 20..pakt + 24].copy_from_slice(&(3072 - priming).to_be_bytes());
        let file = TestFile::new("caf", &bytes);
        let mut reader = DecoderFactory::new().open(file.path()).unwrap().reader;
        if priming == 0 {
            assert!(matches!(reader.read_block().unwrap(), ReadOutcome::Data(_)));
        }
        let progress = reader.progress();
        let checks = std::cell::Cell::new(0);
        let error = reader
            .read_block_with_cancellation(&|| {
                checks.set(checks.get() + 1);
                checks.get() == 2
            })
            .unwrap_err();
        assert_eq!(error, AnalysisError::cancelled());
        assert_eq!(reader.read_block().unwrap_err(), error);
        assert_eq!(reader.progress(), progress);
        assert!(!progress.is_eof());
    }
}

#[test]
fn a_bad_padding_packet_fails_after_all_valid_frames_and_the_error_is_sticky() {
    let mut bytes = fs::read(fixture("hoa1.caf")).unwrap();
    let pakt = bytes.windows(4).position(|w| w == b"pakt").unwrap() + 12;
    // Only the first two packets now contain valid frames. Corrupt the fourth
    // packet without changing its size or any container offsets.
    bytes[pakt + 8..pakt + 16].copy_from_slice(&2013_i64.to_be_bytes());
    bytes[pakt + 20..pakt + 24].copy_from_slice(&2048_i32.to_be_bytes());
    // The upstream late_tail_error vector requires 11 more bits here.
    *bytes.last_mut().unwrap() = 4;
    let file = TestFile::new("caf", &bytes);
    let mut reader = DecoderFactory::new().open(file.path()).unwrap().reader;
    let failure = loop {
        match reader.read_block() {
            Ok(ReadOutcome::Data(_)) => {}
            Ok(ReadOutcome::Eof) => panic!("corrupt padding packet produced a successful EOF"),
            Err(e) => break e,
        }
    };
    assert_eq!(
        (failure.code, failure.stage),
        (ErrorCode::DecodeFailed, AnalysisStage::Decode)
    );
    let progress = reader.progress();
    assert_eq!(progress.decoded_frames(), 2013);
    assert!(!progress.is_eof());
    assert_eq!(reader.read_block().unwrap_err(), failure);
    assert_eq!(reader.progress(), progress);
}

#[test]
fn fast_packet_workers_match_serial_pcm_and_respect_smaller_grants() {
    let reference = raw_bits(&decode_all_samples(&fixture("stereo-fast-f32.wav")).1);
    let eight = NonZeroUsize::new(8).unwrap();
    let stereo_window_bytes = 2 * 2048 * 4;
    for (reservation, width) in [
        (worker_reservation(1), 1),
        (worker_reservation(2), 2),
        (worker_reservation(4), 4),
        (worker_reservation(8), 8),
        (DecodeReservation::new(eight, eight, 1).unwrap(), 1),
        (
            DecodeReservation::new(eight, eight, 4 * stereo_window_bytes).unwrap(),
            2,
        ),
    ] {
        for name in ["stereo.caf", "stereo.m4a"] {
            let (mut opened, execution) = DecoderFactory::with_application_reservation(reservation)
                .open_with_execution(&fixture(name))
                .unwrap();
            assert_eq!(execution.decoder_workers().get(), width);
            assert_eq!(
                execution.engine(),
                if width == 1 {
                    DecodeEngineKind::Serial
                } else {
                    DecodeEngineKind::ApacPacketWorkers
                }
            );
            let mut bits = Vec::new();
            while let ReadOutcome::Data(block) = opened.reader.read_block().unwrap() {
                bits.extend(raw_bits(block.samples()));
            }
            assert_eq!(bits, reference, "{name} width={width}");
            assert_eq!(opened.reader.read_block().unwrap(), ReadOutcome::Eof);
        }
    }
}

#[test]
fn prefetched_discrete_packets_observe_cancellation_inside_priming() {
    let (mut opened, execution) =
        DecoderFactory::with_application_reservation(worker_reservation(8))
            .open_with_execution(&fixture("stereo.m4a"))
            .unwrap();
    assert_eq!(execution.engine(), DecodeEngineKind::ApacPacketWorkers);
    // The first two packets contain only encoder delay.
    let error = opened
        .reader
        .read_block_with_cancellation(&|| true)
        .unwrap_err();
    assert_eq!(error, AnalysisError::cancelled());
    assert_eq!(opened.reader.progress().decoded_frames(), 0);
    assert_eq!(opened.reader.read_block().unwrap_err(), error);
}

#[test]
fn an_apac_spawn_failure_unwinds_a_partially_started_pool() {
    let path = fixture("stereo.caf");
    let error = crate::symphonia_source::open_test_source_with_pool_options(
        &path,
        worker_reservation(8),
        crate::decode_engine::PoolOptions::fail_worker_spawn(3),
    )
    .err()
    .expect("worker 3 must fail to start");
    assert_eq!(error.code, ErrorCode::ResourceExhausted);
    assert!(error.details.as_deref().unwrap().contains("injected APAC"));
}

#[test]
fn discrete_tail_validation_continues_after_all_valid_frames() {
    let mut bytes = fs::read(fixture("stereo.caf")).unwrap();
    let pakt = bytes.windows(4).position(|w| w == b"pakt").unwrap() + 12;
    // Keep the original delay, then expose only the third of nine packets.
    bytes[pakt + 8..pakt + 16].copy_from_slice(&1024_i64.to_be_bytes());
    bytes[pakt + 20..pakt + 24].copy_from_slice(&6144_i32.to_be_bytes());
    // The final packet is the final 538 bytes of this fixture (CAF size 0x84 0x1a).
    let end = bytes.len();
    bytes[end - 538..].fill(0xff);
    let file = TestFile::new("caf", &bytes);
    let mut first_failure = None;
    for width in [1, 2, 8] {
        let mut reader = DecoderFactory::with_application_reservation(worker_reservation(width))
            .open(file.path())
            .unwrap()
            .reader;
        assert!(matches!(reader.read_block().unwrap(), ReadOutcome::Data(_)));
        let error = reader.read_block().unwrap_err();
        assert_eq!(reader.progress().decoded_frames(), 1024);
        assert_eq!(reader.read_block().unwrap_err(), error);
        assert_eq!(&error, first_failure.get_or_insert(error.clone()));
    }
}
