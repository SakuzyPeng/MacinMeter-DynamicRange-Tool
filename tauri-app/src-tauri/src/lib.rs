#![forbid(unsafe_code)]

use macinmeter::{
    AnalysisError, AnalysisEvent, AnalysisStage, AnalyzeRequest, Application, ApplicationJob,
    BatchChunk, BatchChunkSink, BatchCompletion, BatchDetailStore, BatchItem, BatchListItem,
    BatchRequest, CancellationToken, CapabilitySnapshot, ErrorCode, NoopProgressSink, WireEnvelope,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tauri::{Emitter, ipc::Channel};

const FRONTEND_DECODE_PROGRESS_INTERVAL: Duration = Duration::from_millis(50);
const MAX_RETAINED_BATCH_RESULTS: usize = 8;

#[derive(Debug, Clone, Default)]
struct JobRegistry {
    jobs: Arc<Mutex<HashMap<String, CancellationToken>>>,
}

impl JobRegistry {
    fn register(&self, id: &str) -> Result<ActiveJob, AnalysisError> {
        let token = CancellationToken::new();
        self.insert(id, token.clone())?;
        Ok(ActiveJob {
            id: id.to_string(),
            token,
            registry: self.clone(),
        })
    }

    fn insert(&self, id: &str, token: CancellationToken) -> Result<(), AnalysisError> {
        let mut jobs = self
            .jobs
            .lock()
            .map_err(|_| internal_error("job registry is poisoned"))?;
        if jobs.contains_key(id) {
            return Err(AnalysisError::new(
                ErrorCode::InvalidRequest,
                AnalysisStage::Validation,
                "job id is already active",
            ));
        }
        jobs.insert(id.to_string(), token);
        Ok(())
    }

    fn remove(&self, id: &str) {
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.remove(id);
        }
    }

    fn cancel(&self, id: &str) -> Result<bool, AnalysisError> {
        let token = self
            .jobs
            .lock()
            .map_err(|_| internal_error("job registry is poisoned"))?
            .get(id)
            .cloned();
        if let Some(token) = token {
            token.cancel();
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

#[derive(Debug)]
struct ActiveJob {
    id: String,
    token: CancellationToken,
    registry: JobRegistry,
}

impl Drop for ActiveJob {
    fn drop(&mut self) {
        self.registry.remove(&self.id);
    }
}

/// Transitional Tauri ownership for completed details.
///
/// The future egui model can own one `Arc<BatchDetailStore>` directly. Tauri
/// needs an ID registry because a command requesting one detail runs after the
/// batch command has returned. Sessions are explicitly released by the
/// frontend and bounded so abandoned windows cannot retain results without
/// limit.
#[derive(Debug, Clone, Default)]
struct BatchResultRegistry {
    results: Arc<Mutex<HashMap<String, Arc<BatchDetailStore>>>>,
}

impl BatchResultRegistry {
    fn insert(&self, id: &str, details: Arc<BatchDetailStore>) -> Result<(), AnalysisError> {
        let mut results = self
            .results
            .lock()
            .map_err(|_| internal_error("batch result registry is poisoned"))?;
        if results.contains_key(id) {
            return Err(AnalysisError::new(
                ErrorCode::InvalidRequest,
                AnalysisStage::Validation,
                "batch result id is already retained",
            ));
        }
        if results.len() >= MAX_RETAINED_BATCH_RESULTS {
            return Err(AnalysisError::new(
                ErrorCode::ResourceExhausted,
                AnalysisStage::Validation,
                "too many batch result sessions are retained",
            )
            .recoverable(true));
        }
        results.insert(id.to_owned(), details);
        Ok(())
    }

    fn get(&self, id: &str) -> Result<Arc<BatchDetailStore>, AnalysisError> {
        self.results
            .lock()
            .map_err(|_| internal_error("batch result registry is poisoned"))?
            .get(id)
            .cloned()
            .ok_or_else(|| {
                AnalysisError::new(
                    ErrorCode::InvalidRequest,
                    AnalysisStage::Validation,
                    "batch result is no longer available",
                )
                .recoverable(true)
            })
    }

    fn remove(&self, id: &str) -> Result<bool, AnalysisError> {
        Ok(self
            .results
            .lock()
            .map_err(|_| internal_error("batch result registry is poisoned"))?
            .remove(id)
            .is_some())
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RunAnalysisRequest {
    job_id: String,
    path: PathBuf,
    #[serde(default)]
    timing: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RunBatchRequest {
    job_id: String,
    inputs: Vec<PathBuf>,
    recursive: bool,
    #[serde(default)]
    timing: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BatchDetailRequest {
    result_id: String,
    index: usize,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BatchResultRequest {
    result_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DiscoverRequest {
    job_id: String,
    inputs: Vec<PathBuf>,
    recursive: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DiscoveryResponse {
    files: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(
    tag = "outcome",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
enum BatchRunResponse {
    Completed {
        result_id: String,
        tool_version: String,
        completion: BatchCompletion,
    },
    Error {
        envelope: WireEnvelope,
    },
}

impl BatchRunResponse {
    fn error(error: AnalysisError) -> Self {
        Self::Error {
            envelope: WireEnvelope::error(error),
        }
    }
}

#[derive(Debug, Default)]
struct FrontendProgressState {
    last_decode_progress: Option<Instant>,
}

impl FrontendProgressState {
    fn should_emit_decode_progress(&mut self, now: Instant, eof: bool) -> bool {
        let elapsed = self
            .last_decode_progress
            .map(|previous| now.saturating_duration_since(previous));
        if !eof && elapsed.is_some_and(|elapsed| elapsed < FRONTEND_DECODE_PROGRESS_INTERVAL) {
            return false;
        }
        self.last_decode_progress = Some(now);
        true
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum FrontendMessage {
    Event { event: AnalysisEvent },
    BatchSummaries { items: Vec<BatchListItem> },
}

/// Bridges core progress into one invocation-scoped IPC channel.
///
/// Decode progress is intentionally sampled across the whole job. The core can
/// produce one update per PCM block from several file lanes; forwarding every
/// block overwhelms WebView input/IPC on large Windows batches. The core's
/// bounded chunk sink is the separate completed-result path.
struct FrontendProgressSink {
    channel: Channel<FrontendMessage>,
    state: Mutex<FrontendProgressState>,
    details: Arc<BatchDetailStore>,
}

impl FrontendProgressSink {
    fn new(channel: Channel<FrontendMessage>) -> Self {
        Self {
            channel,
            state: Mutex::new(FrontendProgressState::default()),
            details: Arc::new(BatchDetailStore::new()),
        }
    }

    fn details(&self) -> Arc<BatchDetailStore> {
        Arc::clone(&self.details)
    }

    fn finish(&self, completion: BatchCompletion) -> Result<(), AnalysisError> {
        self.details.finish(completion)
    }
}

impl BatchChunkSink for FrontendProgressSink {
    fn emit(&self, chunk: BatchChunk) -> Result<(), AnalysisError> {
        let list = self.details.store_chunk(chunk)?;
        self.channel
            .send(FrontendMessage::BatchSummaries { items: list.items })
            .map_err(|error| {
                AnalysisError::new(
                    ErrorCode::OutputFailed,
                    AnalysisStage::Output,
                    "failed to deliver a batch chunk to the frontend",
                )
                .with_details(error.to_string())
            })
    }
}

impl macinmeter::ProgressSink for FrontendProgressSink {
    fn emit(&self, event: AnalysisEvent) {
        match event {
            AnalysisEvent::DecodeProgress {
                index,
                display_path,
                progress,
            } => {
                let should_emit = self
                    .state
                    .lock()
                    .map(|mut state| {
                        state.should_emit_decode_progress(Instant::now(), progress.is_eof())
                    })
                    .unwrap_or(true);
                if should_emit {
                    let _ = self.channel.send(FrontendMessage::Event {
                        event: AnalysisEvent::DecodeProgress {
                            index,
                            display_path,
                            progress,
                        },
                    });
                }
            }
            event => {
                let _ = self.channel.send(FrontendMessage::Event { event });
            }
        }
    }
}

/// How long decode and analysis occupied, delivered beside the result.
///
/// This rides its own event rather than the envelope because the envelope is
/// the exported, byte-reproducible document: two runs of one file must still
/// serialize identically, and wall time cannot.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct JobTiming {
    job_id: String,
    batch: bool,
    decode_ms: f64,
    decode_span_ms: f64,
    analysis_ms: f64,
    analysis_span_ms: f64,
}

fn emit_timing(
    window: &tauri::Window,
    job_id: &str,
    batch: bool,
    timings: macinmeter::PhaseTimings,
) {
    let _ = window.emit(
        "analysis-timing",
        JobTiming {
            job_id: job_id.to_owned(),
            batch,
            decode_ms: timings.decode().as_secs_f64() * 1_000.0,
            decode_span_ms: timings.decode_span().as_secs_f64() * 1_000.0,
            analysis_ms: timings.analysis().as_secs_f64() * 1_000.0,
            analysis_span_ms: timings.analysis_span().as_secs_f64() * 1_000.0,
        },
    );
}

#[tauri::command]
async fn run_analysis(
    window: tauri::Window,
    registry: tauri::State<'_, JobRegistry>,
    application: tauri::State<'_, Application>,
    request: RunAnalysisRequest,
    on_event: Channel<FrontendMessage>,
) -> Result<WireEnvelope, AnalysisError> {
    if let Err(error) = validate_job_id(&request.job_id) {
        return Ok(WireEnvelope::error(error));
    }
    let registry = registry.inner().clone();
    let active_job = match registry.register(&request.job_id) {
        Ok(job) => job,
        Err(error) => return Ok(WireEnvelope::error(error)),
    };
    let application_job = match application.reserve(&active_job.token) {
        Ok(job) => job,
        Err(error) => return Ok(WireEnvelope::error(error)),
    };

    let job_id = request.job_id;
    let envelope = match tauri::async_runtime::spawn_blocking(move || {
        let sink = FrontendProgressSink::new(on_event);
        let (envelope, timings) =
            execute_analysis(application_job, request.path, request.timing, &sink);
        if let Some(timings) = timings {
            emit_timing(&window, &job_id, false, timings);
        }
        drop(active_job);
        envelope
    })
    .await
    {
        Ok(envelope) => envelope,
        Err(error) => WireEnvelope::error(internal_error(format!(
            "analysis task failed to join: {error}"
        ))),
    };
    Ok(envelope)
}

/// Returns the timings beside the envelope rather than emitting them here, so
/// the analysis path does not need a window and stays directly testable.
fn execute_analysis(
    job: ApplicationJob,
    path: PathBuf,
    timing: bool,
    progress: &dyn macinmeter::ProgressSink,
) -> (WireEnvelope, Option<macinmeter::PhaseTimings>) {
    let request = AnalyzeRequest::new(path);
    if !timing {
        let envelope = job
            .analyze_file(request, progress)
            .map(WireEnvelope::analysis)
            .unwrap_or_else(WireEnvelope::error);
        return (envelope, None);
    }
    match job.analyze_file_timed(request, progress) {
        Ok((report, timings)) => (WireEnvelope::analysis(report), Some(timings)),
        Err(error) => (WireEnvelope::error(error), None),
    }
}

#[tauri::command]
async fn run_batch(
    window: tauri::Window,
    registry: tauri::State<'_, JobRegistry>,
    batch_results: tauri::State<'_, BatchResultRegistry>,
    application: tauri::State<'_, Application>,
    request: RunBatchRequest,
    on_event: Channel<FrontendMessage>,
) -> Result<BatchRunResponse, AnalysisError> {
    if let Err(error) = validate_job_id(&request.job_id) {
        return Ok(BatchRunResponse::error(error));
    }
    let registry = registry.inner().clone();
    let active_job = match registry.register(&request.job_id) {
        Ok(job) => job,
        Err(error) => return Ok(BatchRunResponse::error(error)),
    };
    let application_job = match application.reserve(&active_job.token) {
        Ok(job) => job,
        Err(error) => return Ok(BatchRunResponse::error(error)),
    };

    let job_id = request.job_id;
    let result_registry = batch_results.inner().clone();
    let cleanup_registry = result_registry.clone();
    let cleanup_id = job_id.clone();
    let response = match tauri::async_runtime::spawn_blocking(move || {
        let sink = FrontendProgressSink::new(on_event);
        if let Err(error) = result_registry.insert(&job_id, sink.details()) {
            drop(active_job);
            return BatchRunResponse::error(error);
        }
        let batch_request = BatchRequest {
            inputs: request.inputs,
            recursive: request.recursive,
        };
        let ran = if request.timing {
            application_job
                .run_batch_timed(batch_request, &sink, &sink)
                .map(|(completion, timings)| (completion, Some(timings)))
        } else {
            application_job
                .run_batch(batch_request, &sink, &sink)
                .map(|completion| (completion, None))
        };
        let response = match ran {
            Ok((completion, timings)) => match sink.finish(completion) {
                Ok(()) => {
                    if let Some(timings) = timings {
                        emit_timing(&window, &job_id, true, timings);
                    }
                    BatchRunResponse::Completed {
                        result_id: job_id.clone(),
                        tool_version: macinmeter::VERSION.to_owned(),
                        completion,
                    }
                }
                Err(error) => {
                    let _ = result_registry.remove(&job_id);
                    BatchRunResponse::error(error)
                }
            },
            Err(error) => {
                let _ = result_registry.remove(&job_id);
                BatchRunResponse::error(error)
            }
        };
        drop(active_job);
        response
    })
    .await
    {
        Ok(response) => response,
        Err(error) => {
            let _ = cleanup_registry.remove(&cleanup_id);
            BatchRunResponse::error(internal_error(format!(
                "batch task failed to join: {error}"
            )))
        }
    };
    Ok(response)
}

#[tauri::command]
fn get_batch_item_detail(
    batch_results: tauri::State<'_, BatchResultRegistry>,
    request: BatchDetailRequest,
) -> Result<BatchItem, AnalysisError> {
    validate_job_id(&request.result_id)?;
    batch_results
        .get(&request.result_id)?
        .detail(request.index)?
        .map(|item| item.as_ref().clone())
        .ok_or_else(|| {
            AnalysisError::new(
                ErrorCode::InvalidRequest,
                AnalysisStage::Validation,
                "batch detail index is not available",
            )
            .recoverable(true)
        })
}

#[tauri::command]
async fn get_batch_report(
    batch_results: tauri::State<'_, BatchResultRegistry>,
    request: BatchResultRequest,
) -> Result<WireEnvelope, AnalysisError> {
    validate_job_id(&request.result_id)?;
    let details = batch_results.get(&request.result_id)?;
    tauri::async_runtime::spawn_blocking(move || details.report().map(WireEnvelope::batch))
        .await
        .map_err(|error| internal_error(format!("batch report task failed to join: {error}")))?
}

#[tauri::command]
fn release_batch_results(
    batch_results: tauri::State<'_, BatchResultRegistry>,
    request: BatchResultRequest,
) -> Result<bool, AnalysisError> {
    validate_job_id(&request.result_id)?;
    let details = batch_results.get(&request.result_id)?;
    if details.completion()?.is_none() {
        return Err(AnalysisError::new(
            ErrorCode::InvalidRequest,
            AnalysisStage::Validation,
            "an active batch result cannot be released",
        )
        .recoverable(true));
    }
    batch_results.remove(&request.result_id)
}

#[tauri::command]
async fn discover_inputs(
    registry: tauri::State<'_, JobRegistry>,
    application: tauri::State<'_, Application>,
    request: DiscoverRequest,
) -> Result<DiscoveryResponse, AnalysisError> {
    validate_job_id(&request.job_id)?;
    let registry = registry.inner().clone();
    let active_job = registry.register(&request.job_id)?;
    let application_job = application.reserve(&active_job.token)?;

    tauri::async_runtime::spawn_blocking(move || {
        let progress = NoopProgressSink;
        let files = application_job
            .discover_inputs(&request.inputs, request.recursive, &progress)?
            .into_iter()
            .map(|path| path.display().to_string())
            .collect();
        drop(active_job);
        Ok(DiscoveryResponse { files })
    })
    .await
    .map_err(|error| internal_error(format!("discovery task failed to join: {error}")))?
}

#[tauri::command]
fn get_capabilities() -> CapabilitySnapshot {
    macinmeter::capabilities()
}

#[tauri::command]
fn cancel_job(
    registry: tauri::State<'_, JobRegistry>,
    job_id: String,
) -> Result<bool, AnalysisError> {
    validate_job_id(&job_id)?;
    registry.cancel(&job_id)
}

fn validate_job_id(id: &str) -> Result<(), AnalysisError> {
    if id.trim().is_empty() || id.len() > 128 {
        Err(AnalysisError::new(
            ErrorCode::InvalidRequest,
            AnalysisStage::Validation,
            "job id must contain between 1 and 128 characters",
        ))
    } else {
        Ok(())
    }
}

fn internal_error(message: impl Into<String>) -> AnalysisError {
    AnalysisError::new(ErrorCode::Internal, AnalysisStage::Internal, message)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let result = tauri::Builder::<tauri::Wry>::default()
        .manage(JobRegistry::default())
        .manage(BatchResultRegistry::default())
        .manage(Application::new())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            run_analysis,
            run_batch,
            get_batch_item_detail,
            get_batch_report,
            release_batch_results,
            discover_inputs,
            cancel_job,
            get_capabilities
        ])
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("failed to run MacinMeter GUI: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macinmeter::WirePayload;
    use std::{
        sync::{Condvar, mpsc},
        thread,
        time::Duration,
    };

    #[test]
    fn cancellation_is_scoped_to_one_job() {
        let registry = JobRegistry::default();
        let first = CancellationToken::new();
        let second = CancellationToken::new();
        registry.insert("first", first.clone()).unwrap();
        registry.insert("second", second.clone()).unwrap();

        assert!(registry.cancel("first").unwrap());
        assert!(first.is_cancelled());
        assert!(!second.is_cancelled());
    }

    #[test]
    fn frontend_decode_progress_is_sampled_but_eof_is_immediate() {
        let start = Instant::now();
        let mut state = FrontendProgressState::default();

        assert!(state.should_emit_decode_progress(start, false));
        assert!(
            !state
                .should_emit_decode_progress(start + FRONTEND_DECODE_PROGRESS_INTERVAL / 2, false)
        );
        assert!(
            state.should_emit_decode_progress(start + FRONTEND_DECODE_PROGRESS_INTERVAL / 2, true)
        );
        assert!(
            state.should_emit_decode_progress(start + FRONTEND_DECODE_PROGRESS_INTERVAL * 2, false)
        );
    }

    #[test]
    fn active_job_releases_its_id_when_dropped() {
        let registry = JobRegistry::default();
        {
            let _active = registry.register("job").unwrap();
            assert!(registry.register("job").is_err());
        }
        assert!(registry.register("job").is_ok());
    }

    #[test]
    fn retained_batch_results_are_bounded_and_explicitly_released() {
        let registry = BatchResultRegistry::default();
        for index in 0..MAX_RETAINED_BATCH_RESULTS {
            registry
                .insert(
                    &format!("result-{index}"),
                    Arc::new(BatchDetailStore::new()),
                )
                .unwrap();
        }

        let full = registry
            .insert("one-too-many", Arc::new(BatchDetailStore::new()))
            .expect_err("abandoned result sessions must have a hard bound");
        assert_eq!(full.code, ErrorCode::ResourceExhausted);
        assert!(full.recoverable);

        assert!(registry.remove("result-0").unwrap());
        assert!(registry.get("result-0").is_err());
        registry
            .insert("replacement", Arc::new(BatchDetailStore::new()))
            .unwrap();
    }

    #[test]
    fn runtime_batch_dtos_are_lightweight_and_separate_from_wire_schema() {
        let message = FrontendMessage::BatchSummaries {
            items: vec![BatchListItem {
                index: 3,
                item: macinmeter::BatchItemSummary {
                    display_path: "broken.wav".to_owned(),
                    outcome: macinmeter::BatchItemSummaryOutcome::Failure {
                        error: AnalysisError::new(
                            ErrorCode::MalformedMedia,
                            AnalysisStage::Probe,
                            "test failure",
                        ),
                    },
                },
            }],
        };
        let message = serde_json::to_value(message).unwrap();
        assert_eq!(message["type"], "batch_summaries");
        assert_eq!(message["items"][0]["index"], 3);
        assert_eq!(message["items"][0]["item"]["outcome"]["status"], "failure");
        assert!(message["items"][0]["item"].get("analysis").is_none());

        let response = serde_json::to_value(BatchRunResponse::Completed {
            result_id: "result-id".to_owned(),
            tool_version: macinmeter::VERSION.to_owned(),
            completion: BatchCompletion {
                status: macinmeter::BatchStatus::PartiallySucceeded,
                summary: macinmeter::BatchSummary {
                    total: 2,
                    succeeded: 1,
                    failed: 1,
                },
            },
        })
        .unwrap();
        assert_eq!(response["outcome"], "completed");
        assert_eq!(response["resultId"], "result-id");
        assert_eq!(response["completion"]["summary"]["total"], 2);
        assert!(response.get("schemaVersion").is_none());
    }

    #[test]
    fn capability_command_returns_the_shared_application_snapshot() {
        let snapshot = get_capabilities();
        assert_eq!(snapshot, macinmeter::capabilities());
        assert_eq!(
            snapshot.stable_discovery_extensions,
            ["aif", "aiff", "caf", "flac", "m4a", "mp4", "wav", "wave"]
        );
        assert_eq!(
            snapshot
                .routes
                .iter()
                .filter(|route| route.status == "stable")
                .count(),
            7
        );
        let alac = snapshot
            .routes
            .iter()
            .find(|route| route.container == "mp4" && route.codec == "alac")
            .expect("Tauri capability snapshot must expose ALAC");
        assert_eq!(alac.status, "stable");
        assert_eq!(alac.discovery_extensions, ["m4a", "mp4"]);
    }

    #[test]
    fn tauri_analysis_path_returns_the_shared_application_report() {
        use macinmeter::{ContainerFormat, SourceCodec};
        for (file, container, codec) in [
            (
                "native-alac-v1/alac16-mono-44100.m4a",
                ContainerFormat::Mp4,
                SourceCodec::Alac,
            ),
            (
                "native-apac-v1/stereo.caf",
                ContainerFormat::Caf,
                SourceCodec::Apac,
            ),
            (
                "native-apac-v1/stereo.m4a",
                ContainerFormat::Mp4,
                SourceCodec::Apac,
            ),
        ] {
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/fixtures")
                .join(file);
            let cancellation = CancellationToken::new();
            let progress = macinmeter::NoopProgressSink;
            let application = Application::new();
            let job = application.reserve(&cancellation).unwrap();

            let from_tauri_adapter = execute_analysis(job, path.clone(), false, &progress).0;
            let from_application = Application::new()
                .analyze_file(AnalyzeRequest::new(path))
                .map(WireEnvelope::analysis)
                .unwrap_or_else(WireEnvelope::error);

            assert_eq!(
                from_tauri_adapter.schema_version,
                macinmeter::WIRE_SCHEMA_VERSION
            );
            let WirePayload::Analysis(report) = &from_tauri_adapter.payload else {
                panic!("{file} must return an analysis envelope");
            };
            assert_eq!(report.source().container, container);
            assert_eq!(report.source().codec, codec);
            assert_eq!(from_tauri_adapter, from_application);
        }
    }

    #[test]
    fn shared_application_serializes_jobs_and_queued_cancellation_is_isolated() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/tiny_duration.wav");
        let application = Application::new();
        let registry = JobRegistry::default();
        let first_active = registry.register("first").unwrap();
        let second_active = registry.register("second").unwrap();
        let first_token = first_active.token.clone();
        let first_job = application.reserve(&first_active.token).unwrap();
        let second_job = application.reserve(&second_active.token).unwrap();
        let (first_started_tx, first_started_rx) = mpsc::channel();
        let (second_started_tx, second_started_rx) = mpsc::channel();
        let first_gate = Arc::new((Mutex::new(false), Condvar::new()));
        let first_gate_for_sink = Arc::clone(&first_gate);
        let first_path = path.clone();

        let first_thread = thread::spawn(move || {
            let sink = move |event: AnalysisEvent| {
                if matches!(event, AnalysisEvent::FileStarted { .. }) {
                    first_started_tx.send(()).unwrap();
                    let (released, changed) = &*first_gate_for_sink;
                    let guard = released.lock().unwrap();
                    drop(changed.wait_while(guard, |released| !*released).unwrap());
                }
            };
            let envelope = execute_analysis(first_job, first_path, false, &sink).0;
            drop(first_active);
            envelope
        });
        first_started_rx
            .recv_timeout(Duration::from_secs(1))
            .expect("the first Tauri job should enter analysis");

        let second_thread = thread::spawn(move || {
            let sink = move |event: AnalysisEvent| {
                if matches!(event, AnalysisEvent::FileStarted { .. }) {
                    second_started_tx.send(()).unwrap();
                }
            };
            let envelope = execute_analysis(second_job, path, false, &sink).0;
            drop(second_active);
            envelope
        });
        assert!(
            second_started_rx
                .recv_timeout(Duration::from_millis(100))
                .is_err(),
            "the second Tauri job must remain queued while the first is active"
        );

        assert!(registry.cancel("second").unwrap());
        let second_envelope = second_thread.join().unwrap();
        assert!(matches!(
            second_envelope.payload,
            WirePayload::Error(AnalysisError {
                code: ErrorCode::Cancelled,
                ..
            })
        ));
        assert!(
            !first_token.is_cancelled(),
            "cancelling the queued job must not affect the active job"
        );

        let (released, changed) = &*first_gate;
        *released.lock().unwrap() = true;
        changed.notify_all();
        let first_envelope = first_thread.join().unwrap();
        assert!(matches!(first_envelope.payload, WirePayload::Analysis(_)));
    }
}
