mod crops;
mod heights;

use std::{
    collections::HashMap,
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use axum::{
    Extension, Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use blueprint::{JavaVersion, Opening};
use minecraft::Source;
use tokio::{sync::Semaphore, task::spawn_blocking};
use uuid::Uuid;

type Jobs = Arc<Mutex<HashMap<String, Arc<Job>>>>;

/// One desktop page owns every open world, including pending file choices.
#[derive(Clone, Default)]
pub struct WorldSession(Jobs);

impl WorldSession {
    pub fn cancel_all(&self) {
        for (_, job) in self.0.lock().unwrap().drain() {
            job.cancelled.store(true, Ordering::Relaxed);
        }
    }
}

struct Job {
    active: Mutex<Instant>,
    status: Mutex<Opening>,
    source: Mutex<Option<Arc<Source>>>,
    cancelled: AtomicBool,
    crop: Mutex<crops::Workspace>,
    commit: tokio::sync::Mutex<()>,
}

impl Job {
    fn check(&self) -> Result<()> {
        ensure!(!self.cancelled.load(Ordering::Relaxed), "Cancelled");
        Ok(())
    }

    fn import(&self, path: PathBuf) -> Result<Opening> {
        let source = Source::open(&path, |percent| {
            self.check()?;
            *self.status.lock().unwrap() = Opening::Indexing(percent);
            Ok(())
        })?;
        self.check()?;
        let done = Opening::Worlds(source.worlds().to_vec(), source.warnings.clone());
        *self.source.lock().unwrap() = Some(Arc::new(source));
        Ok(done)
    }
}

// paths are fixed at launch, never supplied by a browser request
#[derive(Default)]
pub struct Inputs {
    pub session: WorldSession,
    pub picker: Option<Picker>,
    pub world: Option<PathBuf>,
    pub jar: Option<PathBuf>,
}

pub type Picker = fn(Input, &AtomicBool) -> Result<Option<PathBuf>>;

pub enum Input {
    Library,
    World,
    Client(JavaVersion),
}

impl Inputs {
    pub fn pick(&self, input: Input, cancel: &AtomicBool) -> Result<Option<PathBuf>> {
        if let Some(pick) = self.picker {
            return pick(input, cancel);
        }
        let path = match input {
            Input::Library => anyhow::bail!("Import a library in the Mac app."),
            Input::World => &self.world,
            Input::Client(_) => &self.jar,
        };
        if path.is_some() {
            return Ok(path.clone());
        }
        let picker = option_env!("BLUECRAFTING_PICKER")
            .context("Choose a local file on macOS, or set a launch-time input")?;
        let mut command = Command::new(picker);
        match input {
            Input::Library => unreachable!(),
            Input::World => command.arg("world"),
            Input::Client(version) => command.args(["jar", version.id()]),
        };
        let mut child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("Cannot start the macOS file chooser")?;
        while child.try_wait()?.is_none() {
            if cancel.load(Ordering::Relaxed) {
                let _ = child.kill();
                let _ = child.wait();
                return Ok(None);
            }
            std::thread::sleep(Duration::from_millis(40));
        }
        let output = child.wait_with_output()?;
        ensure!(
            output.status.success(),
            "Could not open the macOS file chooser. Check permissions and try again. {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let path = String::from_utf8(output.stdout)?;
        let path = path.strip_suffix('\n').unwrap_or(&path);
        Ok((!path.is_empty()).then(|| PathBuf::from(path)))
    }
}

pub fn router(session: &WorldSession) -> Router {
    let jobs = session.0.clone();
    let weak = Arc::downgrade(&jobs);
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(60)).await;
            let Some(jobs) = weak.upgrade() else {
                break;
            };
            jobs.lock().unwrap().retain(|_, job| {
                let ttl = match &*job.status.lock().unwrap() {
                    Opening::Worlds(..) => 3600,
                    Opening::Failed(_) | Opening::Cancelled => 60,
                    Opening::Picking | Opening::Indexing(_) => 120,
                };
                let keep = job.active.lock().unwrap().elapsed() < Duration::from_secs(ttl);
                if !keep {
                    job.cancelled.store(true, Ordering::Relaxed);
                }
                keep
            });
        }
    });
    Router::new()
        .route("/api/worlds", post(start))
        .route("/api/worlds/{id}", get(status).delete(cancel))
        .route("/api/worlds/{id}/{index}/tiles/{tx}/{tz}", get(tile))
        .route("/api/worlds/{id}/{index}/heights", post(heights::suggest))
        .route("/api/worlds/{id}/{index}/refresh", post(refresh))
        .merge(crops::routes())
        .with_state(jobs)
}

fn register(
    jobs: &Jobs,
    status: Opening,
    workspace: crops::Workspace,
) -> crate::library::Reply<(String, Arc<Job>)> {
    let id = Uuid::new_v4().simple().to_string();
    let job = Arc::new(Job {
        active: Mutex::new(Instant::now()),
        status: Mutex::new(status),
        source: Mutex::new(None),
        cancelled: AtomicBool::new(false),
        crop: Mutex::new(workspace),
        commit: tokio::sync::Mutex::new(()),
    });
    {
        let mut jobs = jobs.lock().unwrap();
        if jobs.len() >= 4 {
            return Err((
                StatusCode::TOO_MANY_REQUESTS,
                "Four worlds are already open. Return another tab to the library and retry.",
            ));
        }
        jobs.insert(id.clone(), job.clone());
    }
    Ok((id, job))
}

async fn start(
    State(jobs): State<Jobs>,
    Extension(inputs): Extension<Arc<Inputs>>,
) -> Result<String, (StatusCode, &'static str)> {
    let (id, job) = register(&jobs, Opening::Picking, crops::Workspace::default())?;
    tokio::spawn(async move {
        let worker = job.clone();
        let result =
            spawn_blocking(
                move || match inputs.pick(Input::World, &worker.cancelled)? {
                    Some(path) => worker.import(path),
                    None => Ok(Opening::Cancelled),
                },
            )
            .await;
        *job.status.lock().unwrap() = match result {
            Ok(Ok(status)) => status,
            Ok(Err(e)) => Opening::Failed(format!("{e:#}")),
            Err(_) => Opening::Failed("Cannot read this world. Choose another save.".into()),
        };
    });
    Ok(id)
}

fn lookup(jobs: &Jobs, id: &str) -> Result<Arc<Job>, StatusCode> {
    let job = jobs
        .lock()
        .unwrap()
        .get(id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    *job.active.lock().unwrap() = Instant::now();
    Ok(job)
}

async fn status(
    State(jobs): State<Jobs>,
    Path(id): Path<String>,
) -> Result<Json<Opening>, StatusCode> {
    let job = lookup(&jobs, &id)?;
    Ok(Json(job.status.lock().unwrap().clone()))
}

async fn cancel(State(jobs): State<Jobs>, Path(id): Path<String>) -> StatusCode {
    if let Some(job) = jobs.lock().unwrap().remove(&id) {
        job.cancelled.store(true, Ordering::Relaxed);
    }
    StatusCode::NO_CONTENT
}

pub(crate) static WORKERS: Semaphore = Semaphore::const_new(6);

async fn tile(
    State(jobs): State<Jobs>,
    Path((id, index, x, z)): Path<(String, usize, i32, i32)>,
) -> Result<Response, StatusCode> {
    let job = lookup(&jobs, &id)?;
    let source = job
        .source
        .lock()
        .unwrap()
        .clone()
        .ok_or(StatusCode::CONFLICT)?;
    let permit = WORKERS
        .acquire()
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let result = spawn_blocking(move || {
        let _permit = permit;
        source.tile(index, x, z, || job.check())
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(match result {
        Ok(bytes) => bytes.into_response(),
        Err(reason) => (StatusCode::UNPROCESSABLE_ENTITY, format!("{reason:#}")).into_response(),
    })
}

async fn refresh(
    State(jobs): State<Jobs>,
    Path((id, index)): Path<(String, usize)>,
) -> Result<StatusCode, StatusCode> {
    let source = lookup(&jobs, &id)?
        .source
        .lock()
        .unwrap()
        .clone()
        .ok_or(StatusCode::CONFLICT)?;
    spawn_blocking(move || source.invalidate_regions(index))
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
pub(crate) mod tests;
