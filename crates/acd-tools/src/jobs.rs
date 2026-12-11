//! Worker-thread job manager: submit runs, receive events on a channel, cancel.
//!
//! The UI owns an `mpsc::Receiver<JobEvent>`, polls it each frame (`try_recv`) and never blocks.

use crate::{
    run_blocking, AircraftModel, RunEvent, Stream, ToolError, ToolId, ToolResult, ToolSettings,
};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::thread::JoinHandle;

#[derive(Debug)]
pub enum JobEventKind {
    Started { workdir: std::path::PathBuf },
    Step(String),
    Log(Stream, String),
    Finished(Box<Result<ToolResult, ToolError>>),
}

#[derive(Debug)]
pub struct JobEvent {
    pub job: u64,
    pub tool: ToolId,
    pub kind: JobEventKind,
}

pub struct JobHandle {
    pub id: u64,
    pub tool: ToolId,
    cancel: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

impl JobHandle {
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
    /// Wait for the worker thread (the `Finished` event is sent before this returns).
    pub fn join(self) {
        let _ = self.thread.join();
    }
    pub fn is_finished(&self) -> bool {
        self.thread.is_finished()
    }
}

#[derive(Default)]
pub struct JobManager {
    next: AtomicU64,
}

impl JobManager {
    pub fn new() -> JobManager {
        JobManager::default()
    }

    /// Start a run on a new worker thread. Several jobs may run concurrently.
    pub fn submit(
        &self,
        tool: ToolId,
        model: AircraftModel,
        settings: ToolSettings,
        tx: mpsc::Sender<JobEvent>,
    ) -> JobHandle {
        let id = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        let cancel = Arc::new(AtomicBool::new(false));
        let c2 = cancel.clone();
        let thread = std::thread::Builder::new()
            .name(format!("acd-tool-{tool}-{id}"))
            .spawn(move || {
                let send = |kind| {
                    let _ = tx.send(JobEvent {
                        job: id,
                        tool,
                        kind,
                    });
                };
                let r = run_blocking(tool, &model, &settings, &c2, |e| match e {
                    RunEvent::Workdir(d) => send(JobEventKind::Started { workdir: d }),
                    RunEvent::StepStarted(s) => send(JobEventKind::Step(s)),
                    RunEvent::Log(s, l) => send(JobEventKind::Log(s, l)),
                });
                send(JobEventKind::Finished(Box::new(r)));
            })
            .expect("spawn worker thread");
        JobHandle {
            id,
            tool,
            cancel,
            thread,
        }
    }
}
