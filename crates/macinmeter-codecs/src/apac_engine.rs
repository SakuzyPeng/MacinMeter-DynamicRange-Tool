//! Fast discrete-channel APAC. Each worker prepares one packet independently.
//! The caller alone advances the decoder's overlap and DRC state, in file order.
use crate::{
    DecodeEngineKind, DecodeExecution,
    apac::{PACKET_FRAMES, packet_error},
    decode_engine::{DemuxStep, EngineOutcome, next_track_packet},
    error::{APAC_BACKEND, analysis_error, runtime_error},
    packet::{DecodedPacket, PacketOutcome},
};
use apac_core::{FastDecoder, FastPacketWorker, PreparedPacket};
use macinmeter_domain::{
    AnalysisError, AnalysisStage, ChannelCount, DecodeReservation, ErrorCode, PcmBlock,
};
use std::{
    collections::VecDeque,
    num::NonZeroUsize,
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, SyncSender, sync_channel},
    thread::{self, JoinHandle},
};
use symphonia::core::formats::{FormatReader, Packet};

#[cfg(feature = "performance-probes")]
use {
    crate::performance_probe::{PacketPipelineProbe, WorkerProbeTotals, elapsed_ns},
    std::{sync::Arc, time::Instant},
};

type Job = (Packet, Vec<f32>);

struct Worker {
    jobs: Option<SyncSender<Job>>,
    results: Receiver<PreparedPacket>,
    handle: Option<JoinHandle<()>>,
    recycle: Vec<f32>,
    trim: (u32, u32),
}

impl Worker {
    fn spawn(
        mut decoder: FastPacketWorker,
        index: usize,
        #[cfg(feature = "performance-probes")] probe: Option<Arc<PacketPipelineProbe>>,
    ) -> std::io::Result<Self> {
        let (jobs, input) = sync_channel::<Job>(1);
        let (output, results) = sync_channel(1);
        let handle = thread::Builder::new()
            .name(format!("macinmeter-apac-{index}"))
            .spawn(move || {
                #[cfg(feature = "performance-probes")]
                let lifetime = probe.as_ref().map(|_| Instant::now());
                #[cfg(feature = "performance-probes")]
                let mut totals = WorkerProbeTotals::default();
                while let Ok((packet, buffer)) = input.recv() {
                    #[cfg(feature = "performance-probes")]
                    let start = probe.as_ref().map(|_| Instant::now());
                    let prepared = decoder.prepare_with_buffer(packet.data.into_vec(), buffer);
                    #[cfg(feature = "performance-probes")]
                    if let Some(start) = start {
                        totals.packets += 1;
                        totals.backend_decode_ns += elapsed_ns(start);
                    }
                    if output.send(prepared).is_err() {
                        break;
                    }
                }
                #[cfg(feature = "performance-probes")]
                if let (Some(probe), Some(start)) = (probe, lifetime) {
                    totals.lifetime_ns = elapsed_ns(start);
                    probe.record_worker(index, &totals);
                }
            })?;
        Ok(Self {
            jobs: Some(jobs),
            results,
            handle: Some(handle),
            recycle: Vec::new(),
            trim: (0, 0),
        })
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        // At most one reply is outstanding and the reply channel holds one.
        // Closing the job channel also releases idle and partially started pools.
        self.jobs.take();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

pub(crate) struct ApacEngine {
    path: PathBuf,
    format: Box<dyn FormatReader>,
    track: u32,
    channels: ChannelCount,
    decoder: FastDecoder,
    pcm: Vec<f32>,
    // The first 'pending' workers hold jobs, oldest first. Each slot owns
    // at most one compressed packet and one windowed Float32 buffer.
    workers: VecDeque<Worker>,
    pending: usize,
    max_compressed: usize,
    // A large packet, demux error or EOF must wait for earlier work to commit.
    deferred: Option<DemuxStep>,
    index: u64,
    #[cfg(feature = "performance-probes")]
    probe: Option<Arc<PacketPipelineProbe>>,
    #[cfg(feature = "performance-probes")]
    serial_totals: WorkerProbeTotals,
    #[cfg(feature = "performance-probes")]
    serial_started: Option<Instant>,
}

impl ApacEngine {
    pub(crate) fn open(
        path: &Path,
        format: Box<dyn FormatReader>,
        track: u32,
        decoder: FastDecoder,
        channels: ChannelCount,
        reservation: DecodeReservation,
        options: &crate::decode_engine::PoolOptions,
    ) -> Result<(Self, DecodeExecution), AnalysisError> {
        let samples = channels.as_usize() * PACKET_FRAMES as usize;
        let window_bytes = (2 * samples * size_of::<f32>()) as u64;
        // Leave at least as much room for the compressed input as for the
        // prepared windows. A packet larger than its slot runs on the caller.
        let width = reservation
            .workers()
            .get()
            .min((reservation.max_in_flight_pcm_bytes() / (2 * window_bytes)) as usize);
        let mut workers = VecDeque::new();
        let mut max_compressed = 0;
        let mut execution = DecodeExecution::serial();
        if let Some(count) = NonZeroUsize::new(width).filter(|n| n.get() > 1) {
            max_compressed =
                (reservation.max_in_flight_pcm_bytes() / width as u64 - window_bytes) as usize;
            for i in 0..width {
                let worker = options
                    .spawn_apac_worker(i, || {
                        Worker::spawn(
                            decoder.worker(),
                            i,
                            #[cfg(feature = "performance-probes")]
                            options.probe().cloned(),
                        )
                    })
                    .map_err(|e| {
                        analysis_error(
                            path,
                            ErrorCode::ResourceExhausted,
                            AnalysisStage::Decode,
                            "failed to start an APAC packet worker",
                            Some(e.to_string()),
                        )
                    })?;
                workers.push_back(worker);
            }
            execution = DecodeExecution::packet_workers(
                DecodeEngineKind::ApacPacketWorkers,
                count,
                count,
                0,
            );
        }
        Ok((
            Self {
                path: path.to_owned(),
                format,
                track,
                channels,
                decoder,
                pcm: vec![0.; samples],
                workers,
                pending: 0,
                max_compressed,
                deferred: None,
                index: 0,
                #[cfg(feature = "performance-probes")]
                probe: options.probe().cloned(),
                #[cfg(feature = "performance-probes")]
                serial_totals: WorkerProbeTotals::default(),
                #[cfg(feature = "performance-probes")]
                serial_started: options
                    .probe()
                    .filter(|_| width < 2)
                    .map(|_| Instant::now()),
            },
            execution,
        ))
    }

    fn read_packet(&mut self) -> DemuxStep {
        #[cfg(feature = "performance-probes")]
        let start = self.probe.as_ref().map(|_| Instant::now());
        let step = next_track_packet(&mut self.format, self.track);
        #[cfg(feature = "performance-probes")]
        if let (Some(probe), Some(start)) = (&self.probe, start) {
            probe.add_demux_packet_read(start);
        }
        step
    }

    fn fill_workers(&mut self) {
        while self.pending < self.workers.len() && self.deferred.is_none() {
            let step = self.read_packet();
            match step {
                DemuxStep::Packet(packet) if packet.buf().len() <= self.max_compressed => {
                    let slot = &mut self.workers[self.pending];
                    slot.trim = (packet.trim_start, packet.trim_end);
                    let job = (packet, std::mem::take(&mut slot.recycle));
                    // Only Drop closes this sender. A disconnected input also
                    // disconnects this slot's result, observed in packet order.
                    if let Some(jobs) = &slot.jobs {
                        let _ = jobs.send(job);
                    }
                    self.pending += 1;
                }
                other => self.deferred = Some(other),
            }
        }
    }

    pub(crate) fn next(&mut self) -> Result<EngineOutcome, AnalysisError> {
        self.fill_workers();
        let (start, end) = if self.pending > 0 {
            let slot = &mut self.workers[0];
            #[cfg(feature = "performance-probes")]
            let wait = self.probe.as_ref().map(|_| Instant::now());
            let prepared = slot.results.recv().map_err(|_| {
                analysis_error(
                    &self.path,
                    ErrorCode::Internal,
                    AnalysisStage::Decode,
                    "APAC packet worker stopped before returning its packet",
                    None,
                )
            })?;
            #[cfg(feature = "performance-probes")]
            if let (Some(probe), Some(start)) = (&self.probe, wait) {
                probe.add_caller_result_wait(start);
            }
            #[cfg(feature = "performance-probes")]
            let commit = self.probe.as_ref().map(|_| Instant::now());
            let (_, buffer) = self
                .decoder
                .finish_prepared(prepared, &mut self.pcm)
                .map_err(|e| {
                    runtime_error(
                        &self.path,
                        "failed to decode an audio packet",
                        packet_error(e),
                    )
                })?;
            #[cfg(feature = "performance-probes")]
            if let (Some(probe), Some(start)) = (&self.probe, commit) {
                probe.add_caller_commit(start);
            }
            slot.recycle = buffer;
            let trim = slot.trim;
            self.workers.rotate_left(1);
            self.pending -= 1;
            trim
        } else {
            let step = self.deferred.take().unwrap_or_else(|| self.read_packet());
            match step {
                DemuxStep::Exhausted => return Ok(EngineOutcome::Exhausted),
                DemuxStep::Failed(e) => {
                    return Err(runtime_error(
                        &self.path,
                        "failed to read an audio packet",
                        e,
                    ));
                }
                DemuxStep::Packet(packet) => {
                    #[cfg(feature = "performance-probes")]
                    let start = self.probe.as_ref().map(|_| Instant::now());
                    self.decoder
                        .decode(packet.buf(), &mut self.pcm)
                        .map_err(|e| {
                            runtime_error(
                                &self.path,
                                "failed to decode an audio packet",
                                packet_error(e),
                            )
                        })?;
                    #[cfg(feature = "performance-probes")]
                    if let Some(start) = start {
                        self.serial_totals.packets += 1;
                        self.serial_totals.backend_decode_ns += elapsed_ns(start);
                    }
                    (packet.trim_start, packet.trim_end)
                }
            }
        };
        let channels = self.channels.as_usize();
        let first = start as usize * channels;
        let last = self.pcm.len().checked_sub(end as usize * channels);
        let valid = last
            .and_then(|last| self.pcm.get(first..last))
            .ok_or_else(|| {
                analysis_error(
                    &self.path,
                    ErrorCode::DecodeFailed,
                    AnalysisStage::Decode,
                    "invalid APAC packet trims",
                    None,
                )
            })?;
        #[cfg(feature = "performance-probes")]
        let conversion = self.probe.as_ref().map(|_| Instant::now());
        let outcome = if valid.is_empty() {
            PacketOutcome::Empty
        } else {
            let samples = valid.iter().map(|&v| f64::from(v)).collect();
            let block = PcmBlock::new(samples, self.channels).map_err(|e| {
                e.with_display_path(self.path.display().to_string())
                    .with_backend(APAC_BACKEND)
            })?;
            PacketOutcome::Decoded(DecodedPacket {
                block,
                integrity: None,
            })
        };
        #[cfg(feature = "performance-probes")]
        if let (Some(probe), Some(start)) = (&self.probe, conversion) {
            if self.workers.is_empty() {
                self.serial_totals.pcm_conversion_ns += elapsed_ns(start);
            } else {
                probe.add_caller_commit(start);
            }
        }
        let index = self.index;
        self.index += 1;
        Ok(EngineOutcome::Indexed { index, outcome })
    }

    pub(crate) fn stop(&mut self) {
        #[cfg(feature = "performance-probes")]
        if let Some(probe) = &self.probe {
            if let Some(start) = self.serial_started.take() {
                self.serial_totals.lifetime_ns = elapsed_ns(start);
            }
            if self.serial_totals.packets > 0 {
                probe.record_worker(0, &std::mem::take(&mut self.serial_totals));
            }
        }
        self.workers.clear();
        self.deferred = None;
        self.pending = 0;
    }
}
