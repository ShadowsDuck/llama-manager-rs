use crate::models::RuntimePhase;
use crate::*;
use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AnyWindowHandle, TestAppContext, size};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

pub(super) fn seed_instance(
    app: &mut LlamaManagerApp,
    id: u64,
    model_path: &str,
    state: RuntimePhase,
) {
    use backend::log_store::InstanceSnapshot;
    use backend::server::{InstanceLaunch, Profile, ServerInstance};
    use backend::server::{ServerConfig, ServerRuntime};

    let runtime = Arc::new(ServerRuntime::new(
        app.log_store.clone(),
        InstanceSnapshot {
            id,
            name: format!("test-{id}"),
            port: 8080 + id as u16,
        },
    ));
    let mut instance = ServerInstance::new(InstanceLaunch {
        id,
        config: ServerConfig {
            model_path: model_path.to_string(),
            ..Default::default()
        },
        profile: Profile::Default,
        gpu: None,
        params: None,
        size: None,
        plan: Default::default(),
        runtime,
        gpu_pid: 0,
        live: Arc::new(Mutex::new(backend::server::InstanceLive::default())),
    });
    instance.set_state_for_test(state);
    app.supervisor.push_for_test(instance);
}

pub(super) fn tiny_model() -> LocalModel {
    LocalModel {
        filename: "tiny.gguf".into(),
        path: "C:/ui-test/tiny.gguf".into(),
        quant: "Q4".into(),
        size: "1 MB".into(),
        is_active: true,
        is_external: false,
    }
}

pub(super) struct TestDirs {
    root: PathBuf,
    pub(super) bootstrap_dir: PathBuf,
    pub(super) app_data_dir: PathBuf,
    pub(super) models_dir: PathBuf,
}

impl TestDirs {
    pub(super) fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("ui-test")
            .join(format!(
                "{name}-{}-{}",
                std::process::id(),
                NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
            ));
        let _ = std::fs::remove_dir_all(&root);
        let bootstrap_dir = root.join("bootstrap");
        let app_data_dir = root.join("data");
        let models_dir = app_data_dir.join("models");
        std::fs::create_dir_all(&bootstrap_dir).expect("create test bootstrap dir");
        std::fs::create_dir_all(&models_dir).expect("create test models dir");
        Self {
            root,
            bootstrap_dir,
            app_data_dir,
            models_dir,
        }
    }

    pub(super) fn app_settings(&self) -> backend::settings::AppSettings {
        backend::settings::AppSettings {
            models_dir: self.models_dir.to_string_lossy().to_string(),
            app_data_dir: self.app_data_dir.to_string_lossy().to_string(),
            active_backend: backend::hardware::fast_hardware_placeholder().recommended_backend,
            active_version: String::new(),
            default_model: String::new(),
            auto_update: false,
        }
    }
}

impl Drop for TestDirs {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

pub(super) fn open_test_app(
    cx: &mut TestAppContext,
    dirs: &TestDirs,
) -> (AnyWindowHandle, Entity<LlamaManagerApp>) {
    open_test_app_with_size(cx, dirs, size(px(1160.), px(760.)))
}

pub(super) fn open_test_app_with_size(
    cx: &mut TestAppContext,
    dirs: &TestDirs,
    window_size: gpui_kit::Size<gpui_kit::Pixels>,
) -> (AnyWindowHandle, Entity<LlamaManagerApp>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::ui::theme::apply_llama_dark_theme(cx);
        cx.set_reduce_motion(true);
    });
    let mut app_handle = None;
    let window = cx.open_window(window_size, |window, cx| {
        let app = cx.new(|cx| {
            LlamaManagerApp::with_environment(
                window,
                cx,
                AppEnvironment {
                    bootstrap_dir: dirs.bootstrap_dir.clone(),
                    app_settings: dirs.app_settings(),
                    app_data_dir: dirs.app_data_dir.clone(),
                    data_dir_fallback: false,
                    hw_info: backend::hardware::fast_hardware_placeholder(),
                    hw_live: Arc::new(Mutex::new(
                        backend::hardware_monitor::HardwareLive::default(),
                    )),
                    llama_pids: Arc::new(Mutex::new(Vec::new())),
                },
            )
        });
        app_handle = Some(app.clone());
        Root::new(app, window, cx)
    });
    (window.into(), app_handle.expect("window built the app"))
}

#[test]
fn test_dirs_are_unique_under_build_output_and_removed_on_drop() {
    let first = TestDirs::new("dirs-lifecycle");
    let second = TestDirs::new("dirs-lifecycle");
    assert_ne!(first.root, second.root);
    assert!(
        first
            .root
            .starts_with(Path::new(env!("CARGO_MANIFEST_DIR")).join("target"))
    );
    assert!(first.bootstrap_dir.is_dir());
    assert!(first.models_dir.is_dir());
    let root = first.root.clone();
    drop(first);
    assert!(!root.exists());
    assert!(second.root.is_dir());
}

#[gpui_kit::test]
fn app_uses_temporary_directories_without_background_work(cx: &mut TestAppContext) {
    let dirs = TestDirs::new("app-env");
    let (window, app) = open_test_app(cx, &dirs);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let app = app.read(cx);
        assert_eq!(app.bootstrap_dir, dirs.bootstrap_dir);
        assert_eq!(app.app_data_dir, dirs.app_data_dir);
        assert_eq!(PathBuf::from(&app.app_settings.models_dir), dirs.models_dir);
        assert_eq!(
            PathBuf::from(&app.app_settings.app_data_dir),
            dirs.app_data_dir
        );
        assert!(app.supervisor.is_empty());
        assert!(!app.models_loading);
        assert!(!app.releases_loading);
    })
    .unwrap();
}
