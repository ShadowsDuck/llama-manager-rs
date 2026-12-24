use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::{
    Arc, Condvar, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

use super::launch_args::{ServerConfig, build_server_args, filter_args_by_help};
use crate::backend::cmd_exec::{hidden_command, listener_pid, port_available, process_name};
#[cfg(windows)]
use crate::backend::job_object::JobHandle;
use crate::backend::log_store::{InstanceSnapshot, LogSource, LogStore};
use crate::backend::release::server_exe_name;

pub fn path_exists(path: &str) -> bool {
    Path::new(path).exists()
}

pub(super) struct SpawnRequest<'a> {
    pub exe: &'a Path,
    pub bin_dir: &'a Path,
    pub args: &'a [String],
    pub log_store: Arc<Mutex<LogStore>>,
    pub log_source: LogSource,
}

pub(super) struct SpawnedChild {
    pub process: Box<dyn ManagedProcess>,
    pub warnings: Vec<String>,
}

pub(super) trait ManagedProcess: Send {
    fn pid(&self) -> u32;
    fn try_wait(&mut self) -> Result<Option<String>, String>;
    fn graceful_stop(&mut self, timeout: Duration);
    fn force_terminate(&mut self);
}

pub(super) trait RuntimeAdapter: Send + Sync {
    fn port_available(&self, host: &str, port: u16) -> bool;
    fn port_conflict_message(&self, port: u16) -> String;
    fn fetch_help(&self, exe: &Path) -> String;
    fn spawn(&self, request: SpawnRequest<'_>) -> Result<SpawnedChild, String>;
}

struct OsRuntime;

impl RuntimeAdapter for OsRuntime {
    fn port_available(&self, host: &str, port: u16) -> bool {
        port_available(host, port)
    }

    fn port_conflict_message(&self, port: u16) -> String {
        port_conflict_message(port)
    }

    fn fetch_help(&self, exe: &Path) -> String {
        fetch_server_help(exe)
    }

    fn spawn(&self, request: SpawnRequest<'_>) -> Result<SpawnedChild, String> {
        let mut cmd = hidden_command(&request.exe.to_string_lossy());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt as _;
            cmd.process_group(0);
        }
        cmd.args(request.args)
            .current_dir(request.bin_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        if let Ok(existing_path) = std::env::var("PATH") {
            let sep = if cfg!(target_os = "windows") {
                ";"
            } else {
                ":"
            };
            cmd.env(
                "PATH",
                format!("{}{sep}{existing_path}", request.bin_dir.display()),
            );
        }

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to start llama-server: {e}"))?;

        if let Some(stdout) = child.stdout.take() {
            spawn_log_reader(
                stdout,
                request.log_store.clone(),
                request.log_source.clone(),
            );
        }

        if let Some(stderr) = child.stderr.take() {
            spawn_log_reader(
                stderr,
                request.log_store.clone(),
                request.log_source.clone(),
            );
        }

        let pid = child.id();
        let mut warnings = Vec::new();
        #[cfg(windows)]
        let job = match JobHandle::create() {
            Some(job) => {
                if job.assign(&child) {
                    Some(job)
                } else {
                    warnings.push(
                        "[warn] Could not assign llama-server to a Job Object; falling back to a hard kill on exit."
                            .into(),
                    );
                    None
                }
            }
            None => {
                warnings.push(
                    "[warn] Could not create a Job Object; falling back to a hard kill on exit."
                        .into(),
                );
                None
            }
        };

        Ok(SpawnedChild {
            process: Box::new(OsProcess {
                child,
                pid,
                #[cfg(windows)]
                job,
            }),
            warnings,
        })
    }
}

fn spawn_log_reader<R: std::io::Read + Send + 'static>(
    stream: R,
    log_store: Arc<Mutex<LogStore>>,
    log_source: LogSource,
) {
    std::thread::spawn(move || {
        let reader = BufReader::new(stream);
        for line in reader.lines().map_while(Result::ok) {
            if let Ok(mut store) = log_store.lock() {
                store.append(log_source.clone(), line);
            }
        }
    });
}

struct OsProcess {
    child: Child,
    pid: u32,
    #[cfg(windows)]
    job: Option<JobHandle>,
}

impl ManagedProcess for OsProcess {
    fn pid(&self) -> u32 {
        self.pid
    }

    fn try_wait(&mut self) -> Result<Option<String>, String> {
        self.child
            .try_wait()
            .map(|status| status.map(|status| status.to_string()))
            .map_err(|error| error.to_string())
    }

    fn graceful_stop(&mut self, timeout: Duration) {
        #[cfg(unix)]
        {
            // The child is spawned with `process_group(0)`, so its pid is also the
            // process-group id; signal the whole group.
            unsafe {
                libc::kill(-(self.pid as i32), libc::SIGTERM);
            }

            let deadline = Instant::now() + timeout;
            loop {
                match self.child.try_wait() {
                    Ok(Some(_)) => return,
                    Ok(None) if Instant::now() < deadline => {
                        std::thread::sleep(Duration::from_millis(50));
                    }
                    _ => break,
                }
            }
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        #[cfg(not(unix))]
        {
            let _ = timeout;
            // A hidden console process on Windows has no usable graceful shutdown
            // path (no window to close, no console for CTRL_BREAK), so terminate now.
            self.force_terminate();
        }
    }

    fn force_terminate(&mut self) {
        #[cfg(windows)]
        {
            if let Some(job) = self.job.take() {
                job.terminate();
                let _ = self.child.wait();
                return;
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Builds an actionable message when the configured port is already taken.
fn port_conflict_message(port: u16) -> String {
    match listener_pid(port) {
        Some(pid) => {
            let name = process_name(pid).unwrap_or_else(|| "another process".to_string());
            format!(
                "Port {port} is already in use by {name} (PID {pid}). If this is a leftover \
                 llama-server from an earlier session, close it manually or pick a different port."
            )
        }
        None => format!(
            "Port {port} is already in use by another process. Close it or pick a different port."
        ),
    }
}

fn fetch_server_help(exe: &Path) -> String {
    match hidden_command(&exe.to_string_lossy())
        .arg("--help")
        .output()
    {
        Ok(out) => {
            let mut help = String::from_utf8_lossy(&out.stdout).into_owned();
            help.push_str(&String::from_utf8_lossy(&out.stderr));
            help
        }
        Err(_) => String::new(),
    }
}

struct RunningProcess {
    process: Box<dyn ManagedProcess>,
    bin_dir: PathBuf,
    pid: u32,
}

pub struct ServerRuntime {
    adapter: Arc<dyn RuntimeAdapter>,
    child: Mutex<Option<RunningProcess>>,
    pub running: Arc<AtomicBool>,
    log_store: Arc<Mutex<LogStore>>,
    log_source: LogSource,
    pub polling: AtomicBool,
    poller_wake: (Mutex<()>, Condvar),
    pub started_at: Mutex<Option<Instant>>,
}

impl ServerRuntime {
    pub fn new(log_store: Arc<Mutex<LogStore>>, snapshot: InstanceSnapshot) -> Self {
        Self::with_adapter(log_store, snapshot, Arc::new(OsRuntime))
    }

    pub(super) fn with_adapter(
        log_store: Arc<Mutex<LogStore>>,
        snapshot: InstanceSnapshot,
        adapter: Arc<dyn RuntimeAdapter>,
    ) -> Self {
        Self {
            adapter,
            child: Mutex::new(None),
            running: Arc::new(AtomicBool::new(false)),
            log_source: LogSource::Server(snapshot),
            log_store,
            polling: AtomicBool::new(false),
            poller_wake: (Mutex::new(()), Condvar::new()),
            started_at: Mutex::new(None),
        }
    }

    pub fn append_log(&self, line: String) {
        if let Ok(mut store) = self.log_store.lock() {
            store.append(LogSource::App, line);
        }
    }

    pub fn wait_for_tick(&self, timeout: Duration) {
        if let Ok(guard) = self.poller_wake.0.lock() {
            let _ = self.poller_wake.1.wait_timeout(guard, timeout);
        }
    }

    pub fn start(&self, bin_dir: &Path, cfg: &ServerConfig) -> Result<(), String> {
        self.stop();

        let exe = bin_dir.join(server_exe_name());
        if !exe.exists() {
            return Err(format!(
                "{} not found in {}. Install a backend in Releases first.",
                server_exe_name(),
                bin_dir.display()
            ));
        }

        if !cfg.router_mode {
            if cfg.model_path.trim().is_empty() {
                return Err("No model file selected".into());
            }
            let meta = fs::metadata(&cfg.model_path)
                .map_err(|_| format!("Selected model file does not exist: {}", cfg.model_path))?;
            if meta.len() < 1024 * 1024 {
                return Err(format!("Invalid or empty model file: {}", cfg.model_path));
            }
        } else if cfg.models_dir.trim().is_empty() {
            return Err("Models directory is not configured for Router Mode".into());
        }

        if !self.adapter.port_available(&cfg.host, cfg.port) {
            return Err(self.adapter.port_conflict_message(cfg.port));
        }

        let help = self.adapter.fetch_help(&exe);
        let (args, skipped) = filter_args_by_help(&build_server_args(cfg, &path_exists), &help);
        if help.trim().is_empty() {
            self.append_log(
                "[warn] Could not read llama-server --help; launching with all configured flags."
                    .into(),
            );
        }
        for flag in &skipped {
            self.append_log(format!(
                "[warn] Skipping unsupported flag {flag} for this llama-server build."
            ));
        }

        let spawned = self.adapter.spawn(SpawnRequest {
            exe: &exe,
            bin_dir,
            args: &args,
            log_store: self.log_store.clone(),
            log_source: self.log_source.clone(),
        })?;
        let pid = spawned.process.pid();
        self.append_log(format!(
            "[runtime] Launching {} {} (pid {pid})",
            exe.display(),
            args.join(" ")
        ));
        self.append_log(format!("[runtime] llama-server pid {pid}"));
        for warning in spawned.warnings {
            self.append_log(warning);
        }

        *self.child.lock().unwrap() = Some(RunningProcess {
            process: spawned.process,
            bin_dir: bin_dir.to_path_buf(),
            pid,
        });
        *self.started_at.lock().unwrap() = Some(Instant::now());
        self.running.store(true, Ordering::SeqCst);
        Ok(())
    }

    pub fn stop(&self) {
        let running = self.child.lock().ok().and_then(|mut guard| guard.take());
        // Flip the flag first so the log poller stops while we wait for exit.
        self.running.store(false, Ordering::SeqCst);
        self.poller_wake.1.notify_all();
        if let Some(mut running) = running {
            self.append_log(format!(
                "[runtime] Stopping llama-server (pid {})",
                running.pid
            ));
            running.process.graceful_stop(Duration::from_millis(1500));
        }
        *self.started_at.lock().unwrap() = None;
    }

    pub fn poll_alive(&self) -> bool {
        let mut alive = false;
        if let Ok(mut guard) = self.child.lock()
            && let Some(running) = guard.as_mut()
        {
            match running.process.try_wait() {
                Ok(None) => alive = true,
                Ok(Some(status)) => {
                    self.append_log(format!("[runtime] llama-server exited with {status}"));
                    *guard = None;
                }
                Err(_) => {
                    *guard = None;
                }
            }
        }
        self.running.store(alive, Ordering::SeqCst);
        alive
    }

    pub fn pid(&self) -> Option<u32> {
        let mut guard = self.child.lock().ok()?;
        let running = guard.as_mut()?;
        match running.process.try_wait() {
            Ok(None) => Some(running.pid),
            _ => None,
        }
    }

    pub fn started_at_elapsed(&self) -> Option<Duration> {
        self.started_at
            .lock()
            .ok()
            .and_then(|started| started.map(|instant| instant.elapsed()))
    }

    /// Returns the directory of the executable currently running, if any.
    /// Used before deleting a backend so an in-use install is stopped first.
    pub fn running_bin_dir(&self) -> Option<PathBuf> {
        let mut guard = self.child.lock().ok()?;
        let running = guard.as_mut()?;
        match running.process.try_wait() {
            Ok(None) => Some(running.bin_dir.clone()),
            _ => None,
        }
    }
}

impl Drop for ServerRuntime {
    fn drop(&mut self) {
        // Shutdown must not wait for a graceful timeout.
        if let Ok(guard) = self.child.get_mut()
            && let Some(mut running) = guard.take()
        {
            running.process.force_terminate();
        }
        self.running.store(false, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::log_store::{LogQuery, LogSegment};

    #[test]
    fn log_sequence_tracks_appends_and_clears() {
        let store = Arc::new(Mutex::new(LogStore::new()));
        let runtime = ServerRuntime::new(
            store.clone(),
            InstanceSnapshot {
                id: 1,
                name: "ModelA".to_string(),
                port: 8080,
            },
        );

        runtime.append_log("first".into());
        {
            let locked = store.lock().unwrap();
            let lines = locked.query(&LogQuery::default());
            assert_eq!(lines.len(), 1);
            assert!(lines[0].is_app());
            assert_eq!(lines[0].raw, "first");
            assert!(locked.raw_lines(1).is_empty());
        }

        let after_append = store.lock().unwrap().version();
        store.lock().unwrap().clear(LogSegment::Server);
        assert_eq!(store.lock().unwrap().len(), 1);
        store.lock().unwrap().clear(LogSegment::All);
        assert!(store.lock().unwrap().is_empty());
        assert!(store.lock().unwrap().version() > after_append);
    }

    #[derive(Default)]
    struct FakeState {
        spawned_args: Vec<String>,
        spawned_bin_dir: Option<PathBuf>,
        exit: Option<String>,
        graceful_stops: usize,
        force_terminates: usize,
    }

    struct FakeAdapter {
        state: Arc<Mutex<FakeState>>,
        help: String,
        port_free: bool,
        spawn_error: Option<String>,
        warnings: Vec<String>,
    }

    impl RuntimeAdapter for FakeAdapter {
        fn port_available(&self, _host: &str, _port: u16) -> bool {
            self.port_free
        }

        fn port_conflict_message(&self, port: u16) -> String {
            format!("port {port} busy")
        }

        fn fetch_help(&self, _exe: &Path) -> String {
            self.help.clone()
        }

        fn spawn(&self, request: SpawnRequest<'_>) -> Result<SpawnedChild, String> {
            if let Some(error) = &self.spawn_error {
                return Err(error.clone());
            }
            {
                let mut state = self.state.lock().unwrap();
                state.spawned_args = request.args.to_vec();
                state.spawned_bin_dir = Some(request.bin_dir.to_path_buf());
                state.exit = None;
            }
            Ok(SpawnedChild {
                process: Box::new(FakeProcess {
                    pid: 4242,
                    state: self.state.clone(),
                }),
                warnings: self.warnings.clone(),
            })
        }
    }

    struct FakeProcess {
        pid: u32,
        state: Arc<Mutex<FakeState>>,
    }

    impl ManagedProcess for FakeProcess {
        fn pid(&self) -> u32 {
            self.pid
        }

        fn try_wait(&mut self) -> Result<Option<String>, String> {
            Ok(self.state.lock().unwrap().exit.clone())
        }

        fn graceful_stop(&mut self, _timeout: Duration) {
            let mut state = self.state.lock().unwrap();
            state.graceful_stops += 1;
            state.exit = Some("stopped".into());
        }

        fn force_terminate(&mut self) {
            self.state.lock().unwrap().force_terminates += 1;
        }
    }

    fn runtime_fixture(name: &str) -> (PathBuf, PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "llama-manager-runtime-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let bin_dir = dir.join("bin");
        std::fs::create_dir_all(&bin_dir).unwrap();
        std::fs::write(bin_dir.join(server_exe_name()), b"exe").unwrap();
        let model_path = dir.join("model.gguf");
        std::fs::write(&model_path, vec![0u8; 1024 * 1024 + 1]).unwrap();
        (dir, bin_dir, model_path)
    }

    #[test]
    fn runtime_uses_fake_adapter_for_start_stop_and_teardown() {
        let (dir, bin_dir, model_path) = runtime_fixture("fake");
        let store = Arc::new(Mutex::new(LogStore::new()));
        let state = Arc::new(Mutex::new(FakeState::default()));
        let adapter = Arc::new(FakeAdapter {
            state: state.clone(),
            help: "-m, --model FNAME\n--host HOST\n--port PORT\n-c, --ctx-size N\n".into(),
            port_free: true,
            spawn_error: None,
            warnings: vec!["[warn] fake adapter warning".into()],
        });
        let runtime = ServerRuntime::with_adapter(
            store.clone(),
            InstanceSnapshot {
                id: 7,
                name: "Model".into(),
                port: 8080,
            },
            adapter,
        );
        let cfg = ServerConfig {
            model_path: model_path.to_string_lossy().to_string(),
            metrics: true,
            ..Default::default()
        };

        runtime.start(&bin_dir, &cfg).unwrap();
        assert_eq!(runtime.pid(), Some(4242));
        assert!(runtime.running.load(Ordering::SeqCst));
        assert_eq!(runtime.running_bin_dir(), Some(bin_dir.clone()));
        assert!(runtime.started_at_elapsed().is_some());
        {
            let state = state.lock().unwrap();
            assert_eq!(state.spawned_bin_dir.as_deref(), Some(bin_dir.as_path()));
            assert!(
                state
                    .spawned_args
                    .windows(2)
                    .any(|w| w == ["-m", cfg.model_path.as_str()])
            );
            assert!(
                state
                    .spawned_args
                    .windows(2)
                    .any(|w| w == ["--port", "8080"])
            );
            assert!(!state.spawned_args.contains(&"--metrics".to_string()));
        }
        {
            let locked = store.lock().unwrap();
            let lines = locked.query(&LogQuery::default());
            assert!(
                lines
                    .iter()
                    .any(|line| line.raw.contains("Skipping unsupported flag --metrics"))
            );
            assert!(
                lines
                    .iter()
                    .any(|line| line.raw.contains("[warn] fake adapter warning"))
            );
        }

        assert!(runtime.poll_alive());
        state.lock().unwrap().exit = Some("exit status: 0".into());
        assert!(!runtime.poll_alive());
        assert_eq!(runtime.pid(), None);
        assert!(!runtime.running.load(Ordering::SeqCst));

        runtime.start(&bin_dir, &cfg).unwrap();
        runtime.stop();
        assert_eq!(state.lock().unwrap().graceful_stops, 1);
        assert_eq!(runtime.pid(), None);
        assert!(!runtime.running.load(Ordering::SeqCst));
        assert!(runtime.started_at_elapsed().is_none());

        runtime.start(&bin_dir, &cfg).unwrap();
        drop(runtime);
        assert_eq!(state.lock().unwrap().force_terminates, 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn runtime_rejects_busy_port_and_spawn_errors_from_adapter() {
        let (dir, bin_dir, model_path) = runtime_fixture("errors");
        let store = Arc::new(Mutex::new(LogStore::new()));
        let state = Arc::new(Mutex::new(FakeState::default()));
        let busy = ServerRuntime::with_adapter(
            store.clone(),
            InstanceSnapshot {
                id: 1,
                name: "Model".into(),
                port: 8080,
            },
            Arc::new(FakeAdapter {
                state: state.clone(),
                help: String::new(),
                port_free: false,
                spawn_error: None,
                warnings: Vec::new(),
            }),
        );
        let cfg = ServerConfig {
            model_path: model_path.to_string_lossy().to_string(),
            ..Default::default()
        };
        assert_eq!(
            busy.start(&bin_dir, &cfg),
            Err("port 8080 busy".to_string())
        );
        assert!(!busy.running.load(Ordering::SeqCst));
        assert!(state.lock().unwrap().spawned_args.is_empty());

        let failing = ServerRuntime::with_adapter(
            store,
            InstanceSnapshot {
                id: 2,
                name: "Model".into(),
                port: 8081,
            },
            Arc::new(FakeAdapter {
                state: state.clone(),
                help: String::new(),
                port_free: true,
                spawn_error: Some("spawn failed".into()),
                warnings: Vec::new(),
            }),
        );
        assert_eq!(
            failing.start(&bin_dir, &cfg),
            Err("spawn failed".to_string())
        );
        assert!(!failing.running.load(Ordering::SeqCst));
        assert!(failing.pid().is_none());
        let _ = std::fs::remove_dir_all(dir);
    }
}
