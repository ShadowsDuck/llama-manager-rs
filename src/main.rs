#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod backend;
mod backend_actions;
mod models;
mod ui;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, atomic::AtomicBool};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::component::{
    ActiveTheme, Disableable as _, Icon, IndexPath, Sizable as _, WindowExt as _,
    button::ButtonVariants as _,
    h_flex,
    input::{InputEvent, InputState, TextareaState},
    notification::{Notification, NotificationType},
    scroll::ScrollableElement as _,
    select::{SearchableVec, SelectEvent, SelectState},
    slider::{SliderEvent, SliderState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, CursorStyle, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, MouseButton, ParentElement as _, Render, Role, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, TaskExt as _,
    TitlebarOptions, Window, WindowBounds, WindowOptions, canvas, div, img, px, size,
};

use backend::log_store::{LevelFilter, LogSegment, LogSource, LogStore};
use models::{
    ExecMode, InstalledVersion, LocalModel, ReleaseEntry, Tab, ToastKind,
    default_installed_versions, default_local_models, default_releases,
};
use ui::models::{CTX_STEPS, ModelsTableDelegate, ProfilesTableDelegate};
use ui::theme::{apply_llama_dark_theme, bg_app, bg_card, bg_sidebar, border_subtle};
use ui::{btn, status_pill};

struct ToastNotification;

pub struct LlamaManagerApp {
    /// Stable location of `settings.json` (C-05). Never the user-chosen data dir.
    pub bootstrap_dir: PathBuf,
    pub app_data_dir: PathBuf,
    pub hw_info: backend::hardware::HardwareInfo,
    pub app_settings: backend::settings::AppSettings,
    pub download_cancel: Arc<AtomicBool>,
    pub active_download: Option<backend::models_mgr::DownloadProgress>,
    pub next_toast_id: u64,
    pub releases_loading: bool,

    pub focus_handle: FocusHandle,
    pub active_tab: Tab,
    pub supervisor: backend::server::Supervisor,
    pub selected_instance: Option<u64>,
    pub show_launcher: bool,
    pub stats_open: bool,
    pub gpu_devices: Vec<backend::server::GpuDevice>,
    pub gpu_devices_loading: bool,
    pub launcher_model_size: Option<u64>,
    pub launcher_model_params: Option<backend::gguf_parser::DetectedModelParams>,
    pub hw_live: Arc<Mutex<backend::hardware_monitor::HardwareLive>>,
    pub llama_pids: Arc<Mutex<Vec<u32>>>,
    pub backend_installed: bool,
    pub exec_mode: ExecMode,
    pub gpu_layers: u32,
    pub cpu_threads: u32,
    pub flash_attention: bool,
    pub router_mode: bool,
    pub mlock: bool,
    pub no_mmap: bool,
    pub cont_batching: bool,
    pub enable_embedding: bool,
    pub enable_metrics: bool,
    pub enable_jinja: bool,
    pub config_adv_open: bool,
    pub hovered_model_cells: std::collections::HashSet<(String, u8)>,
    pub profile_session: backend::profiles::ProfileSession,
    pub profile_name_input: Entity<InputState>,
    /// One-shot confirmation for LAN-bound starts (H-13): first Start with
    /// a 0.0.0.0-style host warns, second Start proceeds.
    pub lan_start_pending: bool,

    // Data collections
    pub local_models: Vec<LocalModel>,
    pub installed_versions: Vec<InstalledVersion>,
    pub releases: Vec<ReleaseEntry>,
    pub release_subscriptions: Vec<Subscription>,
    pub update_state: backend::updater::UpdateState,
    pub update_ready_dismissed: bool,
    pub app_exe_path: Option<PathBuf>,
    pub log_store: Arc<Mutex<LogStore>>,
    pub log_store_seen: u64,
    pub log_segment: LogSegment,
    pub log_level_filter: LevelFilter,
    pub log_search: Entity<InputState>,
    pub log_level_select: Entity<SelectState<SearchableVec<SharedString>>>,
    pub logs_pinned: bool,
    pub log_expanded: std::collections::HashSet<u64>,
    pub logs_scroll: ScrollHandle,

    // Sliders
    pub ngl_slider: Entity<SliderState>,
    pub threads_slider: Entity<SliderState>,
    pub ctx_slider: Entity<SliderState>,
    pub panel_est_open: bool,

    // Input states
    pub host_input: Entity<InputState>,
    pub port_input: Entity<InputState>,
    pub context_input: Entity<InputState>,
    pub max_predict_input: Entity<InputState>,
    pub temp_input: Entity<InputState>,
    pub top_p_input: Entity<InputState>,
    pub top_k_input: Entity<InputState>,
    pub min_p_input: Entity<InputState>,
    pub typical_input: Entity<InputState>,
    pub repeat_penalty_input: Entity<InputState>,
    pub repeat_last_n_input: Entity<InputState>,
    pub presence_penalty_input: Entity<InputState>,
    pub frequency_penalty_input: Entity<InputState>,
    pub seed_input: Entity<InputState>,
    pub batch_input: Entity<InputState>,
    pub micro_batch_input: Entity<InputState>,
    pub parallel_slots_input: Entity<InputState>,
    pub threads_http_input: Entity<InputState>,
    pub threads_batch_input: Entity<InputState>,
    pub rope_scale_input: Entity<InputState>,
    pub rope_freq_base_input: Entity<InputState>,
    pub main_gpu_input: Entity<InputState>,
    pub extra_args_input: Entity<TextareaState>,
    pub mmproj_input: Entity<InputState>,
    pub draft_model_input: Entity<InputState>,
    pub models_search: Entity<InputState>,
    pub profiles_search: Entity<InputState>,
    pub panel_search: Entity<InputState>,
    pub models_table: Option<ModelsTableDelegate>,
    pub profiles_table: Option<ProfilesTableDelegate>,
    pub models_version: u64,
    pub models_loading: bool,
    pub models_scan_generation: u64,
    pub models_dir_input: Entity<InputState>,
    pub appdata_dir_input: Entity<InputState>,

    // Select states
    pub model_select: Entity<SelectState<SearchableVec<SharedString>>>,
    pub cache_k_select: Entity<SelectState<SearchableVec<SharedString>>>,
    pub cache_v_select: Entity<SelectState<SearchableVec<SharedString>>>,
    pub rope_scaling_select: Entity<SelectState<SearchableVec<SharedString>>>,
    pub split_mode_select: Entity<SelectState<SearchableVec<SharedString>>>,
    pub reasoning_format_select: Entity<SelectState<SearchableVec<SharedString>>>,
    pub reasoning_effort_select: Entity<SelectState<SearchableVec<SharedString>>>,
    pub default_model_select: Entity<SelectState<SearchableVec<SharedString>>>,
    pub profile_select: Entity<SelectState<SearchableVec<SharedString>>>,

    _subscriptions: Vec<Subscription>,
}

struct AppEnvironment {
    bootstrap_dir: PathBuf,
    app_settings: backend::settings::AppSettings,
    app_data_dir: PathBuf,
    data_dir_fallback: bool,
    hw_info: backend::hardware::HardwareInfo,
    hw_live: Arc<Mutex<backend::hardware_monitor::HardwareLive>>,
    llama_pids: Arc<Mutex<Vec<u32>>>,
}

impl LlamaManagerApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let bootstrap_dir = backend::settings::get_bootstrap_dir();
        let loaded_settings = backend::settings::load_settings(&bootstrap_dir);
        let hw_info = backend::hardware::fast_hardware_placeholder();
        let llama_pids = Arc::new(Mutex::new(Vec::new()));
        let hw_live = backend::hardware_monitor::start(llama_pids.clone());
        let mut app = Self::with_environment(
            window,
            cx,
            AppEnvironment {
                bootstrap_dir,
                app_settings: loaded_settings.settings,
                app_data_dir: loaded_settings.data_dir,
                data_dir_fallback: loaded_settings.data_dir_fallback,
                hw_info,
                hw_live,
                llama_pids,
            },
        );
        app.start_background_tasks(window, cx);
        app
    }

    fn with_environment(window: &mut Window, cx: &mut Context<Self>, env: AppEnvironment) -> Self {
        let AppEnvironment {
            bootstrap_dir,
            app_settings,
            app_data_dir,
            data_dir_fallback,
            hw_info,
            hw_live,
            llama_pids,
        } = env;
        let local_models = default_local_models();
        let model_names: Vec<SharedString> = vec!["No models installed".into()];
        let kv_options: Vec<SharedString> = vec![
            "f16 (Standard)".into(),
            "q8_0 (Balanced VRAM)".into(),
            "q4_0 (Minimal VRAM)".into(),
        ];
        let rope_modes: Vec<SharedString> = vec!["none".into(), "linear".into(), "yarn".into()];
        let split_modes: Vec<SharedString> = vec!["none".into(), "layer".into(), "row".into()];
        let reasoning_formats: Vec<SharedString> = vec![
            "None (Standard / Auto)".into(),
            "DeepSeek Legacy (<think>)".into(),
            "DeepSeek (reasoning_content)".into(),
        ];
        let profile_options: Vec<SharedString> =
            vec!["Default".into(), "Long context".into(), "Fast".into()];
        let reasoning_efforts: Vec<SharedString> = vec![
            "Default".into(),
            "Off".into(),
            "Low".into(),
            "Medium".into(),
            "High".into(),
            "Max".into(),
        ];

        let threads_max = hw_info.threads.max(1) as f32;
        let default_threads = (hw_info.cores.max(1)).min(hw_info.threads) as f32;
        let ngl_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(backend::server::GPU_LAYERS_MAX as f32)
                .step(1.0)
                .default_value(backend::server::GPU_LAYERS_ALL_THRESHOLD as f32)
        });
        let threads_slider = cx.new(|_| {
            SliderState::new()
                .min(1.0)
                .max(threads_max)
                .step(1.0)
                .default_value(default_threads)
        });
        let ctx_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max((CTX_STEPS.len() - 1) as f32)
                .step(1.0)
                .default_value(5.0)
        });
        let sub_ctx = cx.subscribe_in(
            &ctx_slider,
            window,
            |this, _, event: &SliderEvent, window, cx| {
                let (SliderEvent::Change(val) | SliderEvent::Release(val)) = event;
                let index = val.start().round().clamp(0.0, (CTX_STEPS.len() - 1) as f32) as usize;
                let text = CTX_STEPS[index].to_string();
                this.context_input
                    .update(cx, |input, cx| input.set_value(text, window, cx));
                cx.notify();
            },
        );

        let sub_ngl = cx.subscribe(&ngl_slider, |this, _, event: &SliderEvent, cx| {
            let (SliderEvent::Change(val) | SliderEvent::Release(val)) = event;
            let layers = val
                .start()
                .round()
                .clamp(0.0, backend::server::GPU_LAYERS_MAX as f32) as u32;
            this.gpu_layers = layers;
            this.exec_mode = ExecMode::Custom;
            cx.notify();
        });
        let sub_threads = cx.subscribe(&threads_slider, move |this, _, event: &SliderEvent, cx| {
            let (SliderEvent::Change(val) | SliderEvent::Release(val)) = event;
            this.cpu_threads = val.start().round().clamp(1.0, threads_max) as u32;
            cx.notify();
        });

        let log_store = Arc::new(Mutex::new(LogStore::new()));
        if let Ok(mut store) = log_store.lock() {
            store.append(
                LogSource::App,
                format!("[init] App data: {}", app_data_dir.display()),
            );
            store.append(
                LogSource::App,
                format!(
                    "[hw] {} · {} ({})",
                    hw_info.platform_display, hw_info.gpu_name, hw_info.vram
                ),
            );
            store.append(
                LogSource::App,
                format!("[hw] Recommended backend: {}", hw_info.recommended_backend),
            );
            if data_dir_fallback {
                store.append(
                    LogSource::App,
                    format!(
                        "[settings] Saved data dir not found: {} — using {} until it is available",
                        app_settings.app_data_dir,
                        app_data_dir.display()
                    ),
                );
            }
        }

        let mut app = Self {
            bootstrap_dir,
            app_data_dir: app_data_dir.clone(),
            hw_info: hw_info.clone(),
            app_settings: app_settings.clone(),
            download_cancel: Arc::new(AtomicBool::new(false)),
            active_download: None,
            next_toast_id: 1,
            releases_loading: false,

            focus_handle: cx.focus_handle(),
            active_tab: Tab::Overview,
            supervisor: backend::server::Supervisor::new(),
            selected_instance: None,
            show_launcher: true,
            stats_open: false,
            gpu_devices: Vec::new(),
            gpu_devices_loading: true,
            launcher_model_size: None,
            launcher_model_params: None,
            hw_live,
            llama_pids,
            backend_installed: false,
            exec_mode: ExecMode::GpuOnly,
            gpu_layers: backend::server::GPU_LAYERS_ALL_THRESHOLD as u32,
            cpu_threads: default_threads as u32,
            flash_attention: true,
            router_mode: false,
            mlock: false,
            no_mmap: false,
            cont_batching: true,
            enable_embedding: false,
            enable_metrics: true,
            enable_jinja: true,
            config_adv_open: false,
            panel_est_open: false,
            hovered_model_cells: std::collections::HashSet::new(),
            profile_session: backend::profiles::ProfileSession::new(app_data_dir.clone()),
            profile_name_input: cx
                .new(|cx| InputState::new(window, cx).placeholder("Profile name")),
            lan_start_pending: false,

            local_models,
            installed_versions: default_installed_versions(),
            releases: default_releases(),
            release_subscriptions: Vec::new(),
            update_state: backend::updater::UpdateState::new(),
            update_ready_dismissed: false,
            app_exe_path: std::env::current_exe().ok(),
            log_store,
            log_store_seen: 0,
            log_segment: LogSegment::All,
            log_level_filter: LevelFilter::All,
            log_search: cx
                .new(|cx| InputState::new(window, cx).placeholder("Search category or message")),
            log_level_select: cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(vec![
                        "All levels".into(),
                        "Warnings and errors".into(),
                        "Errors only".into(),
                    ]),
                    Some(IndexPath::default()),
                    window,
                    cx,
                )
            }),
            logs_pinned: true,
            log_expanded: std::collections::HashSet::new(),
            logs_scroll: ScrollHandle::new(),

            ngl_slider,
            threads_slider,
            ctx_slider,

            host_input: cx.new(|cx| InputState::new(window, cx).default_value("127.0.0.1")),
            port_input: cx.new(|cx| InputState::new(window, cx).default_value("8080")),
            context_input: cx.new(|cx| InputState::new(window, cx).default_value("4096")),
            max_predict_input: cx.new(|cx| InputState::new(window, cx).default_value("-1")),
            temp_input: cx.new(|cx| InputState::new(window, cx).default_value("0.70")),
            top_p_input: cx.new(|cx| InputState::new(window, cx).default_value("0.90")),
            top_k_input: cx.new(|cx| InputState::new(window, cx).default_value("40")),
            min_p_input: cx.new(|cx| InputState::new(window, cx).default_value("0.05")),
            typical_input: cx.new(|cx| InputState::new(window, cx).default_value("1.00")),
            repeat_penalty_input: cx.new(|cx| InputState::new(window, cx).default_value("1.10")),
            repeat_last_n_input: cx.new(|cx| InputState::new(window, cx).default_value("64")),
            presence_penalty_input: cx.new(|cx| InputState::new(window, cx).default_value("0.0")),
            frequency_penalty_input: cx.new(|cx| InputState::new(window, cx).default_value("0.0")),
            seed_input: cx.new(|cx| InputState::new(window, cx).default_value("-1")),
            batch_input: cx.new(|cx| InputState::new(window, cx).default_value("512")),
            micro_batch_input: cx.new(|cx| InputState::new(window, cx).default_value("512")),
            parallel_slots_input: cx.new(|cx| InputState::new(window, cx).default_value("1")),
            threads_http_input: cx.new(|cx| InputState::new(window, cx).default_value("0")),
            threads_batch_input: cx.new(|cx| InputState::new(window, cx).default_value("0")),
            rope_scale_input: cx.new(|cx| InputState::new(window, cx).default_value("1.0")),
            rope_freq_base_input: cx.new(|cx| InputState::new(window, cx).default_value("0")),
            main_gpu_input: cx.new(|cx| InputState::new(window, cx).default_value("0")),
            extra_args_input: cx.new(|cx| {
                TextareaState::new(window, cx)
                    .placeholder("--alias my-model")
                    .rows(3)
            }),
            mmproj_input: cx.new(|cx| {
                InputState::new(window, cx).placeholder("No vision projector linked (Optional)")
            }),
            draft_model_input: cx.new(|cx| {
                InputState::new(window, cx).placeholder("No drafter model linked (Optional)")
            }),
            models_search: cx.new(|cx| InputState::new(window, cx).placeholder("Search models")),
            profiles_search: cx
                .new(|cx| InputState::new(window, cx).placeholder("Search profiles")),
            panel_search: cx.new(|cx| InputState::new(window, cx).placeholder("Search settings")),
            models_table: None,
            profiles_table: None,
            models_version: 0,
            models_loading: false,
            models_scan_generation: 0,
            models_dir_input: cx.new(|cx| {
                InputState::new(window, cx).default_value(app_settings.models_dir.clone())
            }),
            appdata_dir_input: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(app_data_dir.to_string_lossy().to_string())
            }),

            model_select: cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(model_names.clone()),
                    Some(IndexPath::default()),
                    window,
                    cx,
                )
            }),
            cache_k_select: cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(kv_options.clone()),
                    Some(IndexPath::default()),
                    window,
                    cx,
                )
            }),
            cache_v_select: cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(kv_options),
                    Some(IndexPath::default()),
                    window,
                    cx,
                )
            }),
            rope_scaling_select: cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(rope_modes),
                    Some(IndexPath::default()),
                    window,
                    cx,
                )
            }),
            split_mode_select: cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(split_modes),
                    Some(IndexPath::default()),
                    window,
                    cx,
                )
            }),
            reasoning_format_select: cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(reasoning_formats),
                    Some(IndexPath::default()),
                    window,
                    cx,
                )
            }),
            reasoning_effort_select: cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(reasoning_efforts),
                    Some(IndexPath::default()),
                    window,
                    cx,
                )
            }),
            default_model_select: cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(model_names),
                    Some(IndexPath::default()),
                    window,
                    cx,
                )
            }),
            profile_select: cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(profile_options),
                    Some(IndexPath::default()),
                    window,
                    cx,
                )
            }),

            _subscriptions: vec![sub_ngl, sub_threads, sub_ctx],
        };

        // Models catalog rows: plain delegate data rendered as a simple
        // Table by the card. The delegate reaches back through a weak
        // handle for live run status and row actions.
        app.models_table = Some(ModelsTableDelegate::new(cx.entity().downgrade()));

        // Profiles rows: stateless delegate; sync_profiles_table feeds it
        // the one default-profile row from the selected model.
        app.profiles_table = Some(ProfilesTableDelegate::new());

        let sub_model = cx.subscribe_in(
            &app.model_select,
            window,
            |this, _, event: &SelectEvent<SearchableVec<SharedString>>, window, cx| {
                if let SelectEvent::Confirm(Some(name)) = event {
                    let path = this
                        .local_models
                        .iter()
                        .find(|m| &m.filename == name)
                        .map(|m| m.path.clone());
                    if let Some(path) = path {
                        this.select_model_by_path(&path, window, cx);
                    }
                    cx.notify();
                }
            },
        );
        let sub_default_model = cx.subscribe_in(
            &app.default_model_select,
            window,
            |this, _, event: &SelectEvent<SearchableVec<SharedString>>, window, cx| {
                if let SelectEvent::Confirm(Some(name)) = event {
                    let Some(model) = this
                        .local_models
                        .iter()
                        .find(|m| m.filename.as_ref() == name.as_ref())
                    else {
                        return;
                    };
                    this.app_settings.default_model = model.filename.to_string();
                    let _ =
                        backend::settings::save_settings(&this.bootstrap_dir, &this.app_settings);
                    this.sync_select_models(window, cx);
                    cx.notify();
                }
            },
        );
        app._subscriptions.push(sub_model);
        app._subscriptions.push(sub_default_model);
        // Re-render on text/select edits so the Models search filter and the
        // settings dirty state stay current while typing.
        let notify_inputs = [
            app.models_search.clone(),
            app.profiles_search.clone(),
            app.panel_search.clone(),
            app.host_input.clone(),
            app.port_input.clone(),
            app.context_input.clone(),
            app.max_predict_input.clone(),
            app.temp_input.clone(),
            app.top_p_input.clone(),
            app.top_k_input.clone(),
            app.min_p_input.clone(),
            app.typical_input.clone(),
            app.repeat_penalty_input.clone(),
            app.repeat_last_n_input.clone(),
            app.presence_penalty_input.clone(),
            app.frequency_penalty_input.clone(),
            app.seed_input.clone(),
            app.batch_input.clone(),
            app.micro_batch_input.clone(),
            app.parallel_slots_input.clone(),
            app.threads_http_input.clone(),
            app.threads_batch_input.clone(),
            app.rope_scale_input.clone(),
            app.rope_freq_base_input.clone(),
            app.main_gpu_input.clone(),
            app.mmproj_input.clone(),
            app.draft_model_input.clone(),
        ];
        for entity in &notify_inputs {
            app._subscriptions
                .push(cx.subscribe(entity, |_, _, event: &InputEvent, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                }));
        }
        app._subscriptions.push(cx.subscribe(
            &app.extra_args_input,
            |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        app._subscriptions.push(cx.subscribe_in(
            &app.context_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_ctx_slider(window, cx);
                }
            },
        ));
        app._subscriptions.push(cx.subscribe_in(
            &app.models_search,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_models_table(cx);
                }
            },
        ));
        app._subscriptions.push(cx.subscribe_in(
            &app.log_search,
            window,
            |_, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        app._subscriptions.push(cx.subscribe_in(
            &app.log_level_select,
            window,
            |this, sel, event: &SelectEvent<SearchableVec<SharedString>>, _, cx| {
                if matches!(event, SelectEvent::Confirm(_)) {
                    this.log_level_filter = match sel.read(cx).selected_index(cx) {
                        Some(path) if path.row == 1 => LevelFilter::WarningsAndErrors,
                        Some(path) if path.row == 2 => LevelFilter::ErrorsOnly,
                        _ => LevelFilter::All,
                    };
                    cx.notify();
                }
            },
        ));
        app._subscriptions.push(cx.subscribe_in(
            &app.cache_k_select,
            window,
            |this, sel, event: &SelectEvent<SearchableVec<SharedString>>, window, cx| {
                if matches!(event, SelectEvent::Confirm(_)) {
                    let row = match sel.read(cx).selected_value() {
                        Some(v) if v.starts_with("q8_0") => 1,
                        Some(v) if v.starts_with("q4_0") => 2,
                        _ => 0,
                    };
                    this.cache_v_select.update(cx, |sel_v, cx| {
                        sel_v.set_selected_index(Some(IndexPath::default().row(row)), window, cx)
                    });
                    cx.notify();
                }
            },
        ));
        let notify_selects = [
            app.cache_k_select.clone(),
            app.cache_v_select.clone(),
            app.rope_scaling_select.clone(),
            app.split_mode_select.clone(),
            app.reasoning_format_select.clone(),
            app.reasoning_effort_select.clone(),
        ];
        for entity in &notify_selects {
            app._subscriptions.push(cx.subscribe(
                entity,
                |_, _, event: &SelectEvent<SearchableVec<SharedString>>, cx| {
                    if matches!(event, SelectEvent::Confirm(_)) {
                        cx.notify();
                    }
                },
            ));
        }

        if data_dir_fallback {
            let saved_dir = app.app_settings.app_data_dir.clone();
            let fallback_dir = app.app_data_dir.to_string_lossy().to_string();
            let message = format!(
                "{saved_dir} is unavailable. Using {fallback_dir} for now; the saved path is kept."
            );
            cx.spawn_in(window, async move |this, cx| {
                let _ = this.update_in(cx, |app, window, cx| {
                    app.push_toast(
                        ToastKind::Warning,
                        "Data Dir Not Found",
                        message,
                        window,
                        cx,
                    );
                });
            })
            .detach();
        }

        app
    }

    fn start_background_tasks(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.refresh_models_from_disk_async(
            window,
            cx,
            backend_actions::ModelsScanCompletion::LoadActiveConfig,
        );
        self.refresh_versions();
        self.detect_hardware_async(cx);
        self.load_gpu_devices_async(window, cx);
        self.spawn_ui_poller(cx);
        self.fetch_releases_async(window, cx);
        self.init_update_runtime(window, cx);
    }

    pub fn push_toast(
        &mut self,
        kind: ToastKind,
        title: impl Into<SharedString>,
        message: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let notification_type = match kind {
            ToastKind::Success => NotificationType::Success,
            ToastKind::Info => NotificationType::Info,
            ToastKind::Warning => NotificationType::Warning,
            ToastKind::Error => NotificationType::Error,
        };
        let notification_id = self.next_toast_id;
        self.next_toast_id = self.next_toast_id.wrapping_add(1);
        window.push_notification(
            Notification::new()
                .with_type(notification_type)
                .title(title)
                .message(message)
                .autohide(false)
                .id1::<ToastNotification>(notification_id),
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(3))
                .await;
            let _ = this.update_in(cx, |_app, window, cx| {
                window.remove_notification1::<ToastNotification>(notification_id, cx);
            });
        })
        .detach();
    }

    pub fn push_log(&mut self, msg: impl Into<SharedString>) {
        if let Ok(mut store) = self.log_store.lock() {
            store.append(LogSource::App, msg.into().to_string());
        }
    }

    fn nav_button(
        &self,
        id: &'static str,
        tab: Tab,
        icon: LucideIcon,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.active_tab == tab;
        let theme = cx.theme();
        let active_bg = crate::ui::theme::step();
        let hover_bg = crate::ui::theme::raised();
        let foreground = theme.foreground;
        let muted = crate::ui::theme::text_muted();
        let hover_fg = crate::ui::theme::text_secondary();

        let item = h_flex()
            .id(id)
            .role(Role::Button)
            .aria_label(tab.title())
            .test_support()
            .w_full()
            .px(px(10.))
            .py(px(6.))
            .gap(px(8.))
            .items_center()
            .rounded(crate::ui::theme::RADIUS_FIELD)
            .cursor_pointer()
            .bg(if active {
                active_bg
            } else {
                active_bg.opacity(0.0)
            })
            .border_1()
            .border_color(gpui_kit::Hsla::transparent_black())
            .text_color(if active { foreground } else { muted })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.active_tab = tab;
                this.stats_open = false;
                cx.notify();
            }))
            .child(Icon::new(icon).xsmall())
            .child(div().text_xs().font_medium().child(tab.title()));

        if active {
            item
        } else {
            item.hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        }
    }
}

impl Render for LlamaManagerApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let active_title = self.active_tab.title();
        let full_height_tab = matches!(self.active_tab, Tab::Logs | Tab::Models);

        let content: gpui_kit::AnyElement = match self.active_tab {
            Tab::Overview => self.render_overview(window, cx).into_any_element(),
            Tab::Models => self.render_models(window, cx).into_any_element(),
            Tab::Logs => self.render_logs(window, cx).into_any_element(),
            Tab::Releases => self.render_releases(window, cx).into_any_element(),
            Tab::Settings => self.render_settings(window, cx).into_any_element(),
        };

        let pill_label = if self.supervisor.is_empty() {
            "No server running".to_string()
        } else {
            let loading = self
                .supervisor
                .instances()
                .iter()
                .filter(|i| !i.is_ready())
                .count();
            if loading > 0 {
                format!("{} running · {} loading", self.supervisor.len(), loading)
            } else {
                format!("{} running", self.supervisor.len())
            }
        };
        let pill_active = !self.supervisor.is_empty();
        let is_models_tab = matches!(self.active_tab, Tab::Models);
        let models_instance = self.selected_model_path().and_then(|path| {
            self.supervisor
                .instances()
                .iter()
                .find(|instance| instance.model_path == path)
                .map(|instance| (instance.id, instance.is_ready()))
        });
        let models_badge_label = match self.selected_model_path() {
            Some(path) => self.model_status_label(path),
            None => "No model selected".to_string(),
        };
        let models_instance_id = models_instance.map(|(id, _)| id);
        let models_loading = models_instance.is_some_and(|(_, ready)| !ready);
        let active_dl = self.active_download.clone();
        let staged_update = match &self.update_state.phase {
            backend::updater::UpdatePhase::Staged { version } if !self.update_ready_dismissed => {
                Some(version.clone())
            }
            _ => None,
        };

        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .child(
                h_flex()
                    .size_full()
                    .overflow_hidden()
                    .track_focus(&self.focus_handle)
                    .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                        if event.keystroke.key == "escape" && this.stats_open {
                            this.stats_open = false;
                            cx.notify();
                        }
                    }))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            this.focus_handle.focus(window, cx);
                        }),
                    )
                    .bg(bg_app())
                    .text_color(theme.foreground)
                    // Left Sidebar (#272727)
                    .child(
                        v_flex()
                            .w(px(232.))
                            .h_full()
                            .p(px(14.))
                            .justify_between()
                            .border_r_1()
                            .border_color(border_subtle())
                            .bg(bg_sidebar())
                            .child(
                                v_flex()
                                    .gap(px(16.))
                                    .child(
                                        h_flex()
                                            .px(px(6.))
                                            .gap(px(10.))
                                            .items_center()
                                            .child(
                                                img("app-icon.png").size(px(24.)).rounded(px(6.)),
                                            )
                                            .child(
                                                v_flex()
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .font_semibold()
                                                            .child("Llama Manager"),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(theme.muted_foreground)
                                                            .child("llama.cpp runtime"),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        v_flex()
                                            .gap(px(4.))
                                            .child(self.nav_button(
                                                "nav-overview",
                                                Tab::Overview,
                                                LucideIcon::LayoutDashboard,
                                                cx,
                                            ))
                                            .child(self.nav_button(
                                                "nav-models",
                                                Tab::Models,
                                                LucideIcon::Layers,
                                                cx,
                                            ))
                                            .child(self.nav_button(
                                                "nav-logs",
                                                Tab::Logs,
                                                LucideIcon::Terminal,
                                                cx,
                                            ))
                                            .child(self.nav_button(
                                                "nav-releases",
                                                Tab::Releases,
                                                LucideIcon::Boxes,
                                                cx,
                                            ))
                                            .child(self.nav_button(
                                                "nav-settings",
                                                Tab::Settings,
                                                LucideIcon::Settings,
                                                cx,
                                            )),
                                    ),
                            )
                            // Sidebar Hardware Footer
                            .child(
                                v_flex()
                                    .w_full()
                                    .p(px(10.))
                                    .gap(px(6.))
                                    .rounded(px(8.))
                                    .bg(bg_card())
                                    .border_1()
                                    .border_color(border_subtle())
                                    .text_xs()
                                    .child(hw_row(
                                        "Platform",
                                        self.hw_info.platform_display.clone(),
                                        theme.muted_foreground,
                                    ))
                                    .child(hw_row(
                                        "GPU",
                                        self.hw_info.gpu_name.clone(),
                                        theme.muted_foreground,
                                    ))
                                    .child(hw_row(
                                        "Backend",
                                        self.app_settings.active_backend.to_uppercase(),
                                        theme.foreground,
                                    ))
                                    .child(hw_row(
                                        "VRAM",
                                        self.hw_info.vram.clone(),
                                        theme.muted_foreground,
                                    )),
                            ),
                    )
                    // Main Content Column (#181818)
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_hidden()
                            // Topbar
                            .child(
                                h_flex()
                                    .w_full()
                                    .min_w_0()
                                    .h(px(56.))
                                    .px(px(20.))
                                    .justify_between()
                                    .items_center()
                                    .gap(px(12.))
                                    .border_b_1()
                                    .border_color(border_subtle())
                                    .child(
                                        div()
                                            .id("topbar-title")
                                            .role(Role::Heading)
                                            .aria_label(active_title)
                                            .test_support()
                                            .text_base()
                                            .font_semibold()
                                            .truncate()
                                            .child(active_title),
                                    )
                                    .child(
                                        h_flex()
                                            .gap(px(10.))
                                            .items_center()
                                            .when(!is_models_tab, |row| {
                                                row.child(
                                                    status_pill(pill_label.clone(), pill_active)
                                                        .id("topbar-status-pill")
                                                        .role(Role::Status)
                                                        .aria_label(pill_label)
                                                        .test_support(),
                                                )
                                                .child(
                                                    btn("topbar-stop-all")
                                                        .small()
                                                        .px(px(12.))
                                                        .danger()
                                                        .icon(LucideIcon::Square)
                                                        .label("Stop all")
                                                        .disabled(!pill_active)
                                                        .on_click(cx.listener(
                                                            |this, _, window, cx| {
                                                                this.stop_all_instances(window, cx);
                                                            },
                                                        )),
                                                )
                                            })
                                            .when(is_models_tab, |row| {
                                                let running = models_instance_id.is_some();
                                                let mut start_btn = btn("topbar-model-start-stop")
                                                    .small()
                                                    .label(if models_loading {
                                                        "Loading"
                                                    } else if running {
                                                        "Stop"
                                                    } else {
                                                        "Start"
                                                    });
                                                if !running {
                                                    start_btn = start_btn.primary();
                                                }
                                                if (running && models_loading)
                                                    || (!running
                                                        && (self.models_loading
                                                            || self
                                                                .selected_model_path()
                                                                .is_none()))
                                                {
                                                    start_btn = start_btn.disabled(true);
                                                }
                                                row.child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(theme.muted_foreground)
                                                        .child(format!(
                                                            "{} models",
                                                            self.local_models.len()
                                                        )),
                                                )
                                                .child(status_pill(
                                                    models_badge_label.clone(),
                                                    running && !models_loading,
                                                ))
                                                .child(start_btn.on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        match models_instance_id {
                                                            Some(id) => {
                                                                this.stop_instance(id, window, cx)
                                                            }
                                                            None => this.start_instance(window, cx),
                                                        }
                                                    },
                                                )))
                                            }),
                                    ),
                            )
                            // View Body
                            .child(if full_height_tab {
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .w_full()
                                    .p(if matches!(self.active_tab, Tab::Models) {
                                        px(0.)
                                    } else {
                                        px(20.)
                                    })
                                    .overflow_hidden()
                                    .child(content)
                                    .into_any_element()
                            } else {
                                v_flex()
                                    .id("main-pane-scroll")
                                    .flex_1()
                                    .min_w_0()
                                    .w_full()
                                    .p(px(20.))
                                    .overflow_y_scrollbar()
                                    .child(content)
                                    .into_any_element()
                            }),
                    ),
            )
            // Bottom-Right Floating Toast Stack
            .child(
                v_flex()
                    .absolute()
                    .bottom(px(20.))
                    .right(px(20.))
                    .w(px(360.))
                    .gap(px(8.))
                    .children(active_dl.map(|prog| {
                        ui::download_progress_toast(
                            &prog,
                            cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.download_cancel
                                    .store(true, std::sync::atomic::Ordering::SeqCst);
                                cx.notify();
                            }),
                            cx,
                        )
                    }))
                    .when_some(staged_update, |el, version| {
                        el.child(ui::update_ready_toast(
                            &version,
                            cx.listener(|this, _, window, cx| {
                                cx.stop_propagation();
                                this.on_update_primary_click(window, cx);
                            }),
                            cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.update_ready_dismissed = true;
                                cx.notify();
                            }),
                            cx,
                        ))
                    }),
            )
            .when(self.models_loading, |root| root.child(scan_cursor_canvas()))
    }
}

fn scan_cursor_canvas() -> gpui_kit::Canvas<()> {
    canvas(
        |_, _, _| {},
        |_, _, window, _| {
            window.set_window_cursor_style(CursorStyle::OperationNotAllowed);
        },
    )
}

fn hw_row(
    label: &'static str,
    value: impl Into<SharedString>,
    val_color: gpui_kit::Hsla,
) -> gpui_kit::Div {
    h_flex()
        .w_full()
        .gap(px(8.))
        .justify_between()
        .items_center()
        .child(div().text_color(val_color.opacity(0.8)).child(label))
        .child(
            div()
                .flex_1()
                .truncate()
                .text_right()
                .font_medium()
                .text_color(val_color)
                .child(value.into()),
        )
}

struct AppAssets;

impl gpui_kit::AssetSource for AppAssets {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        if path == "app-icon.png" {
            return Ok(Some(std::borrow::Cow::Borrowed(include_bytes!(
                "../resources/icon.png"
            ))));
        }
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> gpui_kit::Result<Vec<SharedString>> {
        gpui_kit::assets::AllAssets.list(path)
    }
}

fn main() {
    let bootstrap_dir = backend::settings::get_bootstrap_dir();
    let restart_update = std::env::args().any(|arg| arg == backend::updater::RESTART_MARKER);
    let lock_result = if restart_update {
        backend::instance_lock::acquire_with_retry(
            &bootstrap_dir,
            std::time::Duration::from_secs(30),
            std::time::Duration::from_millis(100),
        )
    } else {
        backend::instance_lock::acquire(&bootstrap_dir)
    };
    let _instance_lock = match lock_result {
        Ok(lock) => Some(lock),
        Err(backend::instance_lock::AcquireError::AlreadyRunning) => {
            backend::instance_lock::report_already_running();
            return;
        }
        Err(backend::instance_lock::AcquireError::Unavailable) => {
            eprintln!("warning: single-instance lock unavailable; continuing anyway");
            None
        }
    };

    backend::cmd_exec::trim_working_set();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(30));
            backend::cmd_exec::trim_working_set();
        }
    });

    gpui_kit::application().with_assets(AppAssets).run(|cx| {
        gpui_kit::init(cx);
        apply_llama_dark_theme(cx);
        let bounds = Bounds::centered(None, size(px(1160.), px(760.)), cx);
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(960.), px(640.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Llama Manager".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            cx,
            |window, cx| cx.new(|cx| LlamaManagerApp::new(window, cx)),
        )
        .detach_and_log_err(cx);
    });
}

#[cfg(test)]
mod ui_tests {
    use super::*;
    use crate::backend::log_store::{InstanceSnapshot, LogQuery};
    use crate::models::RuntimePhase;
    use gpui_kit::base::Root;
    use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
    use gpui_kit::{AnyWindowHandle, Role, TestAppContext, px, size};
    use std::path::Path;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn seed_instance(app: &mut LlamaManagerApp, id: u64, model_path: &str, state: RuntimePhase) {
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

    fn tiny_model() -> LocalModel {
        LocalModel {
            filename: "tiny.gguf".into(),
            path: "C:/ui-test/tiny.gguf".into(),
            quant: "Q4".into(),
            size: "1 MB".into(),
            is_active: true,
            is_external: false,
        }
    }

    #[gpui_kit::test]
    fn topbar_idle_pill_disables_stop_all(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("topbar-idle");
        let (window, app) = open_test_app(cx, &dirs);
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(
                window.find("topbar-status-pill").label(),
                Some("No server running")
            );
            assert_eq!(window.find("topbar-stop-all").disabled(), Some(true));
            assert!(app.read(cx).supervisor.is_empty());
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn models_topbar_action_reflects_selection_and_runtime(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("models-topbar-action");
        let (window, app) = open_test_app(cx, &dirs);
        app.update(cx, |app, cx| {
            app.active_tab = Tab::Models;
            cx.notify();
        });
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(
                window.find("topbar-title").label(),
                Some(Tab::Models.title())
            );
            assert_eq!(
                window.find("topbar-model-start-stop").label(),
                Some("Start")
            );
            assert_eq!(
                window.find("topbar-model-start-stop").disabled(),
                Some(true),
                "Start needs a selected model"
            );

            app.update(cx, |app, cx| {
                app.profile_session
                    .select_path(Some("C:/models/alpha.gguf".into()));
                cx.notify();
            });
            window.render_frame(cx);
            assert_eq!(
                window.find("topbar-model-start-stop").label(),
                Some("Start")
            );
            assert_ne!(
                window.find("topbar-model-start-stop").disabled(),
                Some(true)
            );

            app.update(cx, |app, cx| {
                app.models_loading = true;
                cx.notify();
            });
            window.render_frame(cx);
            assert_eq!(
                window.find("topbar-model-start-stop").label(),
                Some("Start")
            );
            assert_eq!(
                window.find("topbar-model-start-stop").disabled(),
                Some(true),
                "Start is disabled during a Model scan"
            );

            app.update(cx, |app, cx| {
                app.models_loading = false;
                seed_instance(app, 1, "C:/models/alpha.gguf", RuntimePhase::Loading);
                cx.notify();
            });
            window.render_frame(cx);
            assert_eq!(
                window.find("topbar-model-start-stop").label(),
                Some("Loading")
            );
            assert_eq!(
                window.find("topbar-model-start-stop").disabled(),
                Some(true)
            );

            app.update(cx, |app, cx| {
                app.supervisor
                    .first_mut_for_test()
                    .unwrap()
                    .set_state_for_test(RuntimePhase::Ready);
                cx.notify();
            });
            window.render_frame(cx);
            assert_eq!(window.find("topbar-model-start-stop").label(), Some("Stop"));
            assert_ne!(
                window.find("topbar-model-start-stop").disabled(),
                Some(true)
            );
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn download_toast_cancel_sets_cancellation(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("download-toast-cancel");
        let (window, app) = open_test_app(cx, &dirs);
        app.update(cx, |app, cx| {
            app.active_download = Some(backend::models_mgr::DownloadProgress {
                filename: "Qwen3-8B-Q4_K_M.gguf".into(),
                downloaded: 512 * 1024 * 1024,
                total: 1024 * 1024 * 1024,
                percentage: 50.0,
                speed_bps: 0.0,
                status: "Downloading".into(),
            });
            cx.notify();
        });
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert!(window.find("cancel-download-toast").visible());
            assert!(!app.read(cx).download_cancel.load(Ordering::SeqCst));

            window.click("cancel-download-toast", cx);

            assert!(app.read(cx).download_cancel.load(Ordering::SeqCst));
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn staged_update_toast_not_now_dismisses_it(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("staged-update-toast");
        let (window, app) = open_test_app(cx, &dirs);
        app.update(cx, |app, cx| {
            app.update_state.phase = backend::updater::UpdatePhase::Staged {
                version: "0.2.0".into(),
            };
            cx.notify();
        });
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find("dismiss-update-toast").label(), Some("Not now"));
            assert!(!app.read(cx).update_ready_dismissed);

            window.click("dismiss-update-toast", cx);

            assert!(app.read(cx).update_ready_dismissed);
            assert!(window.try_find("dismiss-update-toast").is_none());
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn topbar_pill_counts_instances_and_stop_all_clears_them(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("topbar-stop-all");
        let (window, app) = open_test_app(cx, &dirs);
        app.update(cx, |app, cx| {
            seed_instance(app, 1, "C:/models/ready.gguf", RuntimePhase::Ready);
            seed_instance(app, 2, "C:/models/loading.gguf", RuntimePhase::Loading);
            cx.notify();
        });
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(
                window.find("topbar-status-pill").label(),
                Some("2 running · 1 loading")
            );
            assert_ne!(window.find("topbar-stop-all").disabled(), Some(true));

            window.click("topbar-stop-all", cx);

            assert!(app.read(cx).supervisor.is_empty());
            assert_eq!(
                window.find("topbar-status-pill").label(),
                Some("No server running")
            );
            assert_eq!(window.find("topbar-stop-all").disabled(), Some(true));
        })
        .unwrap();
    }

    static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

    struct TestDirs {
        root: PathBuf,
        bootstrap_dir: PathBuf,
        app_data_dir: PathBuf,
        models_dir: PathBuf,
    }

    impl TestDirs {
        fn new(name: &str) -> Self {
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

        fn app_settings(&self) -> backend::settings::AppSettings {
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

    fn open_test_app(
        cx: &mut TestAppContext,
        dirs: &TestDirs,
    ) -> (AnyWindowHandle, Entity<LlamaManagerApp>) {
        open_test_app_with_size(cx, dirs, size(px(1160.), px(760.)))
    }

    fn open_test_app_with_size(
        cx: &mut TestAppContext,
        dirs: &TestDirs,
        window_size: gpui_kit::Size<gpui_kit::Pixels>,
    ) -> (AnyWindowHandle, Entity<LlamaManagerApp>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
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

    #[gpui_kit::test]
    fn sidebar_nav_switches_all_tabs(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("sidebar-nav");
        let (window, app) = open_test_app(cx, &dirs);
        let tabs = [
            ("nav-overview", Tab::Overview),
            ("nav-models", Tab::Models),
            ("nav-logs", Tab::Logs),
            ("nav-releases", Tab::Releases),
            ("nav-settings", Tab::Settings),
        ];
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(
                window.find("topbar-title").label(),
                Some(Tab::Overview.title())
            );
            assert_eq!(app.read(cx).active_tab, Tab::Overview);
            for (nav_id, tab) in tabs {
                window.click(nav_id, cx);
                assert_eq!(window.find("topbar-title").label(), Some(tab.title()));
                assert_eq!(app.read(cx).active_tab, tab);
            }
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn overview_start_without_model_warns_and_does_not_launch(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("overview-no-model");
        let (window, app) = open_test_app(cx, &dirs);
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert!(window.find_all("notification").is_empty());
            window.click("launcher-start", cx);
            window.render_frame(cx);
            assert_eq!(window.find_all("notification").len(), 1);
            assert!(app.read(cx).supervisor.is_empty());
            assert!(!app.read(cx).lan_start_pending);
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn overview_start_with_lan_host_warns_before_launching(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("overview-lan-warn");
        let (window, app) = open_test_app(cx, &dirs);
        cx.update_window(window, |_, window, cx| {
            app.update(cx, |app, cx| {
                app.local_models.push(tiny_model());
                app.profile_session
                    .select_path(Some("C:/ui-test/tiny.gguf".into()));
                app.host_input
                    .update(cx, |input, cx| input.set_value("0.0.0.0", window, cx));
            });
            window.render_frame(cx);
            assert!(window.find_all("notification").is_empty());
            window.click("launcher-start", cx);
            window.render_frame(cx);
            assert_eq!(window.find_all("notification").len(), 1);
            assert!(app.read(cx).lan_start_pending);
            assert!(app.read(cx).supervisor.is_empty());
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn overview_launcher_chips_follow_selected_model_config(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("overview-chips");
        let (window, app) = open_test_app(cx, &dirs);
        cx.update_window(window, |_, window, cx| {
            app.update(cx, |app, cx| {
                app.local_models.push(tiny_model());
                app.profile_session
                    .select_path(Some("C:/ui-test/tiny.gguf".into()));
                app.context_input
                    .update(cx, |input, cx| input.set_value("8192", window, cx));
                app.cache_k_select.update(cx, |select, cx| {
                    select.set_selected_index(Some(IndexPath::default().row(1)), window, cx)
                });
            });
            window.render_frame(cx);
            assert_eq!(window.find("Context").label(), Some("Context: 8K"));
            assert_eq!(window.find("KV cache").label(), Some("KV cache: q8_0"));
            assert_eq!(window.find("Port").label(), Some("Port: 8080"));
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn overview_edit_model_and_instance_switching(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("overview-switching");
        let (window, app) = open_test_app(cx, &dirs);
        cx.update_window(window, |_, window, cx| {
            app.update(cx, |app, cx| {
                app.local_models.push(tiny_model());
                app.profile_session
                    .select_path(Some("C:/ui-test/tiny.gguf".into()));
                seed_instance(app, 1, "C:/ui-test/tiny.gguf", RuntimePhase::Ready);
                app.show_launcher = true;
                cx.notify();
            });
            window.render_frame(cx);
            window.click("launcher-edit-model", cx);
            window.render_frame(cx);
            assert_eq!(app.read(cx).active_tab, Tab::Models);
            assert_eq!(
                app.read(cx).selected_model_path(),
                Some("C:/ui-test/tiny.gguf")
            );

            window.click("nav-overview", cx);
            window.render_frame(cx);
            window.click(("inst-tab", 1usize), cx);
            window.render_frame(cx);
            assert_eq!(app.read(cx).selected_instance, Some(1));
            assert!(!app.read(cx).show_launcher);

            window.click("add-instance", cx);
            window.render_frame(cx);
            assert!(app.read(cx).show_launcher);
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn overview_stats_popover_shows_seeded_values_and_closes_on_escape(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("overview-stats");
        let (window, app) = open_test_app(cx, &dirs);
        cx.update_window(window, |_, window, cx| {
            app.update(cx, |app, cx| {
                app.local_models.push(tiny_model());
                seed_instance(app, 1, "C:/ui-test/tiny.gguf", RuntimePhase::Ready);
                app.selected_instance = Some(1);
                app.show_launcher = false;
                if let Some(server) = app.supervisor.first_mut_for_test() {
                    server.set_metrics_for_test(backend::server::RuntimeSnapshot {
                        avg_tps: Some(42.5),
                        avg_prompt_tps: Some(312.0),
                        prompt_tokens_total: Some(1500.0),
                        predicted_tokens_total: Some(640.0),
                        prompt_seconds_total: Some(4.8),
                        predicted_seconds_total: Some(15.1),
                        ..Default::default()
                    });
                }
                app.focus_handle.focus(window, cx);
                cx.notify();
            });
            window.render_frame(cx);
            assert!(window.try_find("overview-stats-panel").is_none());

            window.click("overview-stats-btn", cx);
            window.render_frame(cx);
            assert!(window.try_find("overview-stats-panel").is_some());
            assert_eq!(
                window.find("stats-row-Decode").label(),
                Some("Decode: 42.5 tok/s")
            );
            assert_eq!(
                window.find("stats-row-Prompt processing").label(),
                Some("Prompt processing: 312 tok/s")
            );

            window.dispatch_keystroke(gpui_kit::Keystroke::parse("escape").unwrap(), cx);
            window.render_frame(cx);
            assert!(!app.read(cx).stats_open);
            assert!(window.try_find("overview-stats-panel").is_none());
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn overview_detail_actions_edit_copy_test_request_and_console(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("overview-detail-actions");
        let (window, app) = open_test_app_with_size(cx, &dirs, size(px(1160.), px(1400.)));
        cx.update_window(window, |_, window, cx| {
            app.update(cx, |app, cx| {
                app.local_models.push(tiny_model());
                seed_instance(app, 1, "C:/ui-test/tiny.gguf", RuntimePhase::Starting);
                app.selected_instance = Some(1);
                app.show_launcher = false;
                cx.notify();
            });
            window.render_frame(cx);

            assert_eq!(window.find(("test-request", 1usize)).disabled(), Some(true));
            assert_eq!(
                window.find(("test-request", 1usize)).label(),
                Some("Send test request")
            );

            app.update(cx, |app, cx| {
                if let Some(server) = app.supervisor.first_mut_for_test() {
                    server.set_state_for_test(RuntimePhase::Ready);
                    server.host = "127.0.0.1".into();
                    server.port = 8080;
                }
                cx.notify();
            });
            window.render_frame(cx);
            assert_ne!(window.find(("test-request", 1usize)).disabled(), Some(true));

            app.update(cx, |app, cx| {
                if let Some(server) = app.supervisor.first_mut_for_test() {
                    server.set_test_pending_for_test(true);
                }
                cx.notify();
            });
            window.render_frame(cx);
            assert_eq!(window.find(("test-request", 1usize)).disabled(), Some(true));
            assert_eq!(
                window.find(("test-request", 1usize)).label(),
                Some("Testing…")
            );

            window.click(("copy-endpoint", 1usize), cx);
            window.render_frame(cx);
            assert_eq!(
                cx.read_from_clipboard().and_then(|item| item.text()),
                Some("http://127.0.0.1:8080/v1".into())
            );
            assert_eq!(window.find_all("notification").len(), 1);

            window.click("detail-edit-model", cx);
            window.render_frame(cx);
            assert_eq!(app.read(cx).active_tab, Tab::Models);
            assert_eq!(
                app.read(cx).selected_model_path(),
                Some("C:/ui-test/tiny.gguf")
            );

            window.click("nav-overview", cx);
            window.render_frame(cx);
            window.click("open-console", cx);
            window.render_frame(cx);
            assert_eq!(app.read(cx).active_tab, Tab::Logs);
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn logs_launch_command_expands_and_collapses(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("logs-command");
        let (window, app) = open_test_app(cx, &dirs);
        let launching = "Launching C:\\tools\\llama-server.exe --model C:\\models\\gemma-3-27b-it-Q4_K_M.gguf --host 127.0.0.1 --port 8080 --ctx-size 32768 --n-gpu-layers 99 (pid 4242)";
        let full_command = "C:\\tools\\llama-server.exe --model C:\\models\\gemma-3-27b-it-Q4_K_M.gguf --host 127.0.0.1 --port 8080 --ctx-size 32768 --n-gpu-layers 99";
        app.update(cx, |app, _| {
            app.log_store
                .lock()
                .expect("log store lock")
                .append(LogSource::App, launching);
        });
        let seq = app.read_with(cx, |app, _| {
            app.log_store
                .lock()
                .expect("log store lock")
                .query(&LogQuery::default())
                .last()
                .map(|line| line.seq)
                .expect("seeded launching line")
        });
        let toggle_id = format!("logs-cmd-{seq}");
        let full_id = format!("logs-cmd-full-{seq}");
        cx.update_window(window, |_, window, cx| {
            window.click("nav-logs", cx);
            window.render_frame(cx);

            let toggle = window.find(toggle_id.clone());
            assert_eq!(toggle.label(), Some("Show command"));
            assert_eq!(toggle.expanded(), Some(false));
            assert!(window.try_find(full_id.clone()).is_none());

            window.click(toggle_id.clone(), cx);
            let toggle = window.find(toggle_id.clone());
            assert_eq!(toggle.label(), Some("Hide command"));
            assert_eq!(toggle.expanded(), Some(true));
            assert_eq!(window.find(full_id.clone()).label(), Some(full_command));

            window.click(toggle_id.clone(), cx);
            let toggle = window.find(toggle_id);
            assert_eq!(toggle.label(), Some("Show command"));
            assert_eq!(toggle.expanded(), Some(false));
            assert!(window.try_find(full_id).is_none());
        })
        .unwrap();
    }

    fn seed_models(
        app: &Entity<LlamaManagerApp>,
        cx: &mut gpui_kit::App,
        dir: &Path,
        names: &[&str],
    ) {
        let models: Vec<LocalModel> = names
            .iter()
            .map(|name| LocalModel {
                filename: (*name).into(),
                path: dir.join(name).to_string_lossy().to_string(),
                quant: "Q4_K_M".into(),
                size: "4.0 GB".into(),
                is_active: false,
                is_external: false,
            })
            .collect();
        app.update(cx, |app, cx| {
            app.local_models = models;
            app.sync_models_table(cx);
            cx.notify();
        });
    }

    fn model_row_names(app: &Entity<LlamaManagerApp>, cx: &gpui_kit::App) -> Vec<String> {
        app.read(cx)
            .models_table
            .as_ref()
            .map(|table| {
                table
                    .rows()
                    .iter()
                    .map(|row| row.filename.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    #[gpui_kit::test]
    fn models_search_filters_rows_and_shows_no_match(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("models-search");
        let (window, app) = open_test_app(cx, &dirs);
        cx.update_window(window, |_, window, cx| {
            window.click("nav-models", cx);
            seed_models(
                &app,
                cx,
                &dirs.models_dir,
                &["qwen2.5-7b.gguf", "llama-3.2-3b.gguf"],
            );
            window.render_frame(cx);
            assert!(window.try_find("models-empty").is_none());

            let search_id = ("input", app.read(cx).models_search.entity_id());
            window.click(search_id, cx);
            window.input("qwen", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let search_id = ("input", app.read(cx).models_search.entity_id());
            assert_eq!(window.find(search_id).value(), Some("qwen"));
            assert_eq!(model_row_names(&app, cx), ["qwen2.5-7b.gguf"]);

            window.input("zzz", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let search_id = ("input", app.read(cx).models_search.entity_id());
            assert!(model_row_names(&app, cx).is_empty());
            assert_eq!(
                window.find("models-empty").label(),
                Some("No models match.")
            );
            assert_eq!(window.find(search_id).value(), Some("qwenzzz"));
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn models_sort_heads_cycle_default_ascending_descending(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("models-sort");
        let (window, app) = open_test_app(cx, &dirs);
        cx.update_window(window, |_, window, cx| {
            window.click("nav-models", cx);
            seed_models(
                &app,
                cx,
                &dirs.models_dir,
                &["b-model.gguf", "a-model.gguf", "c-model.gguf"],
            );
            window.render_frame(cx);
            assert_eq!(
                model_row_names(&app, cx),
                ["b-model.gguf", "a-model.gguf", "c-model.gguf"]
            );

            window.click(("models-sort-head", 0usize), cx);
            assert_eq!(
                model_row_names(&app, cx),
                ["a-model.gguf", "b-model.gguf", "c-model.gguf"]
            );

            window.click(("models-sort-head", 0usize), cx);
            assert_eq!(
                model_row_names(&app, cx),
                ["c-model.gguf", "b-model.gguf", "a-model.gguf"]
            );

            window.click(("models-sort-head", 0usize), cx);
            assert_eq!(
                model_row_names(&app, cx),
                ["b-model.gguf", "a-model.gguf", "c-model.gguf"]
            );
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn models_row_selection_opens_panel_and_loads_profiles(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("models-select");
        let model_path = dirs
            .models_dir
            .join("alpha.gguf")
            .to_string_lossy()
            .to_string();
        let profiles = backend::profiles::ModelProfiles {
            active_id: "profile-1".into(),
            profiles: vec![
                backend::profiles::ModelProfile {
                    id: backend::profiles::DEFAULT_PROFILE_ID.into(),
                    name: backend::profiles::DEFAULT_PROFILE_NAME.into(),
                    is_default: true,
                    config: backend::server::ServerConfig {
                        model_path: model_path.clone(),
                        ..Default::default()
                    },
                },
                backend::profiles::ModelProfile {
                    id: "profile-1".into(),
                    name: "Long context".into(),
                    is_default: false,
                    config: backend::server::ServerConfig {
                        model_path: model_path.clone(),
                        port: 9090,
                        context_size: 8192,
                        ..Default::default()
                    },
                },
            ],
        };
        backend::profiles::save_model_profiles(
            &dirs.app_data_dir,
            Path::new(&model_path),
            &profiles,
        )
        .expect("seed profiles in temporary app data dir");
        let (window, app) = open_test_app(cx, &dirs);
        cx.update_window(window, |_, window, cx| {
            window.click("nav-models", cx);
            seed_models(&app, cx, &dirs.models_dir, &["alpha.gguf"]);
            window.render_frame(cx);
            assert_eq!(
                window.find("models-panel-empty").label(),
                Some(
                    "Select a model to configure. Saved per-model settings open here when a row is selected."
                )
            );
            assert_eq!(
                window.find("models-profiles-empty").label(),
                Some("Select a model to see its default profile.")
            );

            window.click(("model-row", 0usize), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let state = app.read(cx);
            assert_eq!(state.selected_model_path(), Some(model_path.as_str()));
            let set = state.model_profiles().expect("profiles loaded");
            assert_eq!(set.active_profile().name, "Long context");
            assert_eq!(set.profiles.len(), 2);
            let rows = state
                .profiles_table
                .as_ref()
                .expect("profiles table")
                .rows();
            assert_eq!(rows.len(), 2);
            assert!(
                rows.iter()
                    .any(|row| row.name == "Long context" && row.is_active)
            );
            assert_eq!(
                window.find("models-panel-title").label(),
                Some("alpha.gguf / Long context")
            );
            window.click("panel-advanced-sw", cx);
            window.render_frame(cx);
            let state = app.read(cx);
            assert_eq!(
                window.find(("input", state.port_input.entity_id())).value(),
                Some("9090")
            );
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn models_copy_command_uses_preview_and_shows_toast(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("models-copy");
        let (window, app) = open_test_app(cx, &dirs);
        cx.update_window(window, |_, window, cx| {
            window.click("nav-models", cx);
            seed_models(&app, cx, &dirs.models_dir, &["alpha.gguf"]);
            window.render_frame(cx);
            assert_eq!(window.find("models-copy-command").disabled(), Some(true));
            window.click(("model-row", 0usize), cx);
        })
        .unwrap();
        cx.run_until_parked();
        let command = cx
            .update_window(window, |_, window, cx| {
                window.render_frame(cx);
                assert_ne!(window.find("models-copy-command").disabled(), Some(true));
                let command = window
                    .find("models-command-preview")
                    .label()
                    .expect("launch command preview")
                    .to_string();
                assert!(command.starts_with("--host"), "got preview: {command}");
                window.click("models-copy-command", cx);
                window.render_frame(cx);
                assert_eq!(window.find_all("notification").len(), 1);
                command
            })
            .unwrap();
        cx.update(|cx| {
            assert_eq!(
                cx.read_from_clipboard().and_then(|item| item.text()),
                Some(command)
            );
        });
        cx.update_window(window, |_, window, cx| {
            app.update(cx, |app, cx| {
                app.models_loading = true;
                cx.notify();
            });
            window.render_frame(cx);
            assert_eq!(window.find("models-copy-command").disabled(), Some(true));
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn models_scan_disables_browse_controls(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("models-scan");
        let (window, app) = open_test_app(cx, &dirs);
        cx.update_window(window, |_, window, cx| {
            window.click("nav-models", cx);
            seed_models(&app, cx, &dirs.models_dir, &["alpha.gguf"]);
            window.render_frame(cx);
            window.click(("model-row", 0usize), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            app.update(cx, |app, cx| {
                app.models_loading = true;
                cx.notify();
            });
            window.render_frame(cx);
            let search_id = ("input", app.read(cx).models_search.entity_id());
            for id in [
                "models-dir-settings",
                "import-gguf-models",
                "models-refresh",
                "panel-fit-vram",
                "panel-autodetect",
                "models-copy-command",
            ] {
                assert_eq!(window.find(id).disabled(), Some(true), "{id} disabled");
            }
            assert!(
                window
                    .within(search_id)
                    .find("input-state")
                    .disabled()
                    .unwrap_or(false)
                    || app.read(cx).models_loading
            );

            app.update(cx, |app, cx| {
                app.models_loading = false;
                cx.notify();
            });
            window.render_frame(cx);
            assert_ne!(window.find("models-refresh").disabled(), Some(true));
            assert_ne!(window.find(search_id).disabled(), Some(true));
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn models_panel_renders_seeded_configuration(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("models-panel");
        let model_path = dirs
            .models_dir
            .join("alpha.gguf")
            .to_string_lossy()
            .to_string();
        let config = backend::server::ServerConfig {
            model_path: model_path.clone(),
            execution_mode: "custom".into(),
            host: "192.168.1.20".into(),
            port: 9090,
            gpu_layers: 12,
            context_size: 8192,
            flash_attention: false,
            cache_type_k: "q8_0".into(),
            max_predict: 2048,
            mlock: true,
            parallel_slots: 3,
            temperature: 0.5,
            ..Default::default()
        };
        let profiles = backend::profiles::ModelProfiles {
            active_id: backend::profiles::DEFAULT_PROFILE_ID.into(),
            profiles: vec![backend::profiles::ModelProfile {
                id: backend::profiles::DEFAULT_PROFILE_ID.into(),
                name: backend::profiles::DEFAULT_PROFILE_NAME.into(),
                is_default: true,
                config,
            }],
        };
        backend::profiles::save_model_profiles(
            &dirs.app_data_dir,
            Path::new(&model_path),
            &profiles,
        )
        .expect("seed profile in temporary app data dir");
        let (window, app) = open_test_app(cx, &dirs);
        cx.update_window(window, |_, window, cx| {
            window.click("nav-models", cx);
            seed_models(&app, cx, &dirs.models_dir, &["alpha.gguf"]);
            window.render_frame(cx);
            window.click(("model-row", 0usize), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click("panel-advanced-sw", cx);
            window.render_frame(cx);
            {
                let state = app.read(cx);
                assert_eq!(state.exec_mode, ExecMode::Custom);
                assert_eq!(state.gpu_layers, 12);
                assert_eq!(
                    window
                        .find(("input", state.context_input.entity_id()))
                        .value(),
                    Some("8192")
                );
                assert_eq!(
                    window.find(("input", state.port_input.entity_id())).value(),
                    Some("9090")
                );
                assert_eq!(
                    window.find(("input", state.host_input.entity_id())).value(),
                    Some("192.168.1.20")
                );
                assert_eq!(
                    window
                        .find(("input", state.parallel_slots_input.entity_id()))
                        .value(),
                    Some("3")
                );
                assert_eq!(
                    window.find(("input", state.temp_input.entity_id())).value(),
                    Some("0.50")
                );
                assert_eq!(
                    window
                        .find(("slider", state.ctx_slider.entity_id()))
                        .numeric_value(),
                    Some(6.0)
                );
                assert_eq!(
                    window
                        .find(("slider", state.ngl_slider.entity_id()))
                        .numeric_value(),
                    Some(12.0)
                );
                assert_eq!(window.find("panel-flash-attn-sw").checked(), Some(false));
                assert_eq!(
                    window
                        .find(("select", state.cache_k_select.entity_id()))
                        .value(),
                    Some("q8_0 (Balanced VRAM)")
                );
                assert_eq!(window.find("panel-gpu-manual").role(), Some(Role::Button));
                assert_eq!(window.find("panel-mlock").checked(), Some(true));
                assert_eq!(window.find(("panel-maxpill", 3usize)).label(), Some("2K"));
            }

            app.update(cx, |app, cx| {
                app.panel_search
                    .update(cx, |input, cx| input.set_value("max", window, cx));
                cx.notify();
            });
            window.render_frame(cx);
            window.click(("panel-maxpill", 2usize), cx);
            assert_eq!(app.read(cx).max_predict_input.read(cx).value(), "1024");
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn models_dirty_tracking_reset_and_save_persist_profile(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("models-dirty-save");
        let model_path = dirs
            .models_dir
            .join("alpha.gguf")
            .to_string_lossy()
            .to_string();
        let initial_config = backend::server::ServerConfig {
            model_path: model_path.clone(),
            context_size: 4096,
            port: 8080,
            ..Default::default()
        };
        let profiles = backend::profiles::ModelProfiles {
            active_id: backend::profiles::DEFAULT_PROFILE_ID.into(),
            profiles: vec![backend::profiles::ModelProfile {
                id: backend::profiles::DEFAULT_PROFILE_ID.into(),
                name: backend::profiles::DEFAULT_PROFILE_NAME.into(),
                is_default: true,
                config: initial_config,
            }],
        };
        backend::profiles::save_model_profiles(
            &dirs.app_data_dir,
            Path::new(&model_path),
            &profiles,
        )
        .expect("seed profile in temporary app data dir");

        let (window, app) = open_test_app(cx, &dirs);
        cx.update_window(window, |_, window, cx| {
            window.click("nav-models", cx);
            seed_models(&app, cx, &dirs.models_dir, &["alpha.gguf"]);
            window.render_frame(cx);
            window.click(("model-row", 0usize), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find("panel-reset").disabled(), Some(true));
            assert_eq!(window.find("panel-save").disabled(), Some(true));
            assert_eq!(
                window.find("panel-dirty-indicator").label(),
                Some("All changes saved")
            );

            app.update(cx, |app, cx| {
                app.context_input
                    .update(cx, |input, cx| input.set_value("16384", window, cx));
                cx.notify();
            });
            window.render_frame(cx);
            assert_ne!(window.find("panel-reset").disabled(), Some(true));
            assert_ne!(window.find("panel-save").disabled(), Some(true));
            assert_eq!(
                window.find("panel-dirty-indicator").label(),
                Some("Unsaved changes")
            );

            window.click("panel-reset", cx);
            window.render_frame(cx);
            assert_eq!(app.read(cx).context_input.read(cx).value(), "4096");
            assert_eq!(window.find("panel-reset").disabled(), Some(true));
            assert_eq!(window.find("panel-save").disabled(), Some(true));
            assert_eq!(
                window.find("panel-dirty-indicator").label(),
                Some("All changes saved")
            );

            app.update(cx, |app, cx| {
                app.context_input
                    .update(cx, |input, cx| input.set_value("16384", window, cx));
                cx.notify();
            });
            window.render_frame(cx);
            window.click("panel-save", cx);
            window.render_frame(cx);
            assert_eq!(window.find("panel-reset").disabled(), Some(true));
            assert_eq!(window.find("panel-save").disabled(), Some(true));
            assert_eq!(
                window.find("panel-dirty-indicator").label(),
                Some("All changes saved")
            );
            assert_eq!(window.find_all("notification").len(), 1);
        })
        .unwrap();

        let reloaded =
            backend::profiles::load_model_profiles(&dirs.app_data_dir, Path::new(&model_path));
        assert_eq!(reloaded.active_profile().config.context_size, 16384);
    }

    #[gpui_kit::test]
    fn models_dirty_switch_blocks_model_change(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("models-dirty-switch");
        let alpha = dirs.models_dir.join("alpha.gguf");
        let alpha_str = alpha.to_string_lossy().to_string();
        let (window, app) = open_test_app_with_size(cx, &dirs, size(px(1400.), px(1200.)));
        cx.update_window(window, |_, window, cx| {
            window.click("nav-models", cx);
            seed_models(&app, cx, &dirs.models_dir, &["alpha.gguf", "beta.gguf"]);
            window.render_frame(cx);
            window.click(("model-row", 0usize), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(app.read(cx).selected_model_path(), Some(alpha_str.as_str()));
            app.update(cx, |app, cx| {
                app.context_input
                    .update(cx, |input, cx| input.set_value("16384", window, cx));
                cx.notify();
            });
            window.render_frame(cx);
            window.click(("model-row", 4usize), cx);
            window.render_frame(cx);
            assert_eq!(app.read(cx).selected_model_path(), Some(alpha_str.as_str()));
            assert_eq!(app.read(cx).context_input.read(cx).value(), "16384");
            assert_eq!(window.find_all("notification").len(), 1);
        })
        .unwrap();
    }

    fn write_tiny_gguf(path: &Path, context_length: u32) {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"GGUF");
        bytes.extend_from_slice(&3u32.to_le_bytes());
        bytes.extend_from_slice(&0u64.to_le_bytes());
        bytes.extend_from_slice(&2u64.to_le_bytes());
        let write_str = |buf: &mut Vec<u8>, s: &str| {
            buf.extend_from_slice(&(s.len() as u64).to_le_bytes());
            buf.extend_from_slice(s.as_bytes());
        };
        write_str(&mut bytes, "general.architecture");
        bytes.extend_from_slice(&8u32.to_le_bytes());
        write_str(&mut bytes, "llama");
        write_str(&mut bytes, "llama.context_length");
        bytes.extend_from_slice(&4u32.to_le_bytes());
        bytes.extend_from_slice(&context_length.to_le_bytes());
        std::fs::write(path, bytes).expect("write tiny gguf fixture");
    }

    #[gpui_kit::test]
    fn models_panel_helpers_search_autodetect_fit_vram_and_router_shortcut(
        cx: &mut TestAppContext,
    ) {
        let dirs = TestDirs::new("models-panel-helpers");
        let model_path = dirs.models_dir.join("helper.gguf");
        write_tiny_gguf(&model_path, 16384);
        let model_path_str = model_path.to_string_lossy().to_string();

        let (window, app) = open_test_app_with_size(cx, &dirs, size(px(1160.), px(1400.)));
        cx.update_window(window, |_, window, cx| {
            window.click("nav-models", cx);
            seed_models(&app, cx, &dirs.models_dir, &["helper.gguf"]);
            window.render_frame(cx);
            window.click(("model-row", 0usize), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);

            app.update(cx, |app, cx| {
                app.panel_search.update(cx, |input, cx| {
                    input.set_value("zzzz-no-such-setting", window, cx)
                });
                cx.notify();
            });
            window.render_frame(cx);
            assert!(window.try_find("panel-no-match").is_some());
            assert!(window.try_find("panel-flash-attn-sw").is_none());

            app.update(cx, |app, cx| {
                app.panel_search
                    .update(cx, |input, cx| input.set_value("", window, cx));
                cx.notify();
            });
            window.render_frame(cx);
            assert!(window.try_find("panel-no-match").is_none());

            window.click("panel-autodetect", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(app.read(cx).context_input.read(cx).value(), "16384");
            assert_eq!(
                app.read(cx).selected_model_path(),
                Some(model_path_str.as_str())
            );

            app.update(cx, |app, cx| {
                app.launcher_model_size = Some(4 * 1024 * 1024 * 1024);
                app.gpu_devices = vec![backend::server::GpuDevice {
                    id: "0".into(),
                    name: "Test GPU".into(),
                    total_bytes: 8 * 1024 * 1024 * 1024,
                    free_bytes: 4 * 1024 * 1024 * 1024,
                }];
                app.context_input
                    .update(cx, |input, cx| input.set_value("32768", window, cx));
                cx.notify();
            });
            window.render_frame(cx);
            window.click("panel-fit-vram", cx);
            window.render_frame(cx);
            let fitted: i32 = app
                .read(cx)
                .context_input
                .read(cx)
                .value()
                .parse()
                .expect("numeric fitted context");
            assert!(
                fitted < 32768,
                "expected context lowered below 32768, got {fitted}"
            );

            window.click("panel-advanced-sw", cx);
            app.update(cx, |app, cx| {
                app.panel_search
                    .update(cx, |input, cx| input.set_value("router", window, cx));
                cx.notify();
            });
            window.render_frame(cx);
            window.click("panel-router-mode-sw", cx);
            window.render_frame(cx);
            assert!(app.read(cx).router_mode);
            window.click("panel-models-dir-settings", cx);
            window.render_frame(cx);
            assert_eq!(app.read(cx).active_tab, Tab::Settings);
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn models_profiles_switch_create_rename_and_delete(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("models-profiles");
        let model_path = dirs
            .models_dir
            .join("alpha.gguf")
            .to_string_lossy()
            .to_string();
        let profiles = backend::profiles::ModelProfiles {
            active_id: backend::profiles::DEFAULT_PROFILE_ID.into(),
            profiles: vec![
                backend::profiles::ModelProfile {
                    id: backend::profiles::DEFAULT_PROFILE_ID.into(),
                    name: backend::profiles::DEFAULT_PROFILE_NAME.into(),
                    is_default: true,
                    config: backend::server::ServerConfig {
                        model_path: model_path.clone(),
                        context_size: 4096,
                        ..Default::default()
                    },
                },
                backend::profiles::ModelProfile {
                    id: "fast".into(),
                    name: "Fast".into(),
                    is_default: false,
                    config: backend::server::ServerConfig {
                        model_path: model_path.clone(),
                        context_size: 8192,
                        ..Default::default()
                    },
                },
            ],
        };
        backend::profiles::save_model_profiles(
            &dirs.app_data_dir,
            Path::new(&model_path),
            &profiles,
        )
        .expect("seed profiles in temp app data dir");

        let (window, app) = open_test_app_with_size(cx, &dirs, size(px(1400.), px(1200.)));
        cx.update_window(window, |_, window, cx| {
            window.click("nav-models", cx);
            seed_models(&app, cx, &dirs.models_dir, &["alpha.gguf"]);
            window.render_frame(cx);
            window.click(("model-row", 0usize), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(
                window.find(("profile-row", 0usize)).label(),
                Some("Default (Active)")
            );
            assert_eq!(window.find(("profile-row", 4usize)).label(), Some("Fast"));

            window.click(("profile-row", 4usize), cx);
            window.render_frame(cx);
            assert_eq!(
                app.read(cx).model_profiles().map(|p| p.active_id.as_str()),
                Some("fast")
            );
            assert_eq!(app.read(cx).context_input.read(cx).value(), "8192");

            window.click("panel-profile-save-foot", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            window.within("dialog").click("profile-create-ok", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(
                app.read(cx).model_profiles().map(|p| p.profiles.len()),
                Some(2)
            );
            app.update(cx, |app, cx| {
                app.profile_name_input
                    .update(cx, |input, cx| input.set_value("Long", window, cx));
                cx.notify();
            });
            window.render_frame(cx);
            window.within("dialog").click("profile-create-ok", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(
                app.read(cx).model_profiles().map(|p| p.profiles.len()),
                Some(3)
            );
            assert_eq!(
                app.read(cx)
                    .model_profiles()
                    .map(|p| p.active_profile().name.as_str()),
                Some("Long")
            );

            let fast_ix = app
                .read(cx)
                .profiles_table
                .as_ref()
                .and_then(|t| t.rows().iter().position(|r| r.id == "fast"))
                .expect("fast profile row index");
            window.click(("profile-rename", fast_ix), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            app.update(cx, |app, cx| {
                app.profile_name_input
                    .update(cx, |input, cx| input.set_value("", window, cx));
                cx.notify();
            });
            window.render_frame(cx);
            window.within("dialog").click("profile-rename-ok", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert!(
                app.read(cx)
                    .model_profiles()
                    .is_some_and(|p| p.profiles.iter().any(|x| x.name == "Fast"))
            );
            app.update(cx, |app, cx| {
                app.profile_name_input
                    .update(cx, |input, cx| input.set_value("Turbo", window, cx));
                cx.notify();
            });
            window.render_frame(cx);
            window.within("dialog").click("profile-rename-ok", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert!(
                app.read(cx)
                    .model_profiles()
                    .is_some_and(|p| p.profiles.iter().any(|x| x.name == "Turbo"))
            );

            let turbo_ix = app
                .read(cx)
                .profiles_table
                .as_ref()
                .and_then(|t| t.rows().iter().position(|r| r.name == "Turbo"))
                .expect("turbo profile row index");
            window.click(("profile-delete", turbo_ix), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            window.within("dialog").click("close", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(
                app.read(cx).model_profiles().map(|p| p.profiles.len()),
                Some(3)
            );
            let turbo_ix = app
                .read(cx)
                .profiles_table
                .as_ref()
                .and_then(|t| t.rows().iter().position(|r| r.name == "Turbo"))
                .expect("turbo profile row index");
            window.click(("profile-delete", turbo_ix), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            window.within("dialog").click("profile-delete-confirm", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let profiles = app.read(cx).model_profiles().expect("profiles");
            assert_eq!(profiles.profiles.len(), 2);
            assert!(profiles.profiles.iter().any(|p| p.name == "Long"));
            assert!(!profiles.profiles.iter().any(|p| p.name == "Turbo"));
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn models_delete_confirmation_cancels_and_deletes_only_selected_model(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("models-delete");
        let alpha_path = dirs.models_dir.join("alpha.gguf");
        let beta_path = dirs.models_dir.join("beta.gguf");
        let payload = vec![0u8; 1024 * 1024];
        std::fs::write(&alpha_path, &payload).expect("write alpha fixture");
        std::fs::write(&beta_path, &payload).expect("write beta fixture");

        let (window, app) = open_test_app_with_size(cx, &dirs, size(px(1400.), px(1200.)));
        cx.update_window(window, |_, window, cx| {
            window.click("nav-models", cx);
            seed_models(&app, cx, &dirs.models_dir, &["alpha.gguf", "beta.gguf"]);
            window.render_frame(cx);
            window.click(("row-delete", 0usize), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            assert!(window.try_find("model-delete-confirm").is_some());
            window.within("dialog").click("close", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert!(alpha_path.exists());
            assert!(beta_path.exists());
            window.click(("row-delete", 0usize), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            window.within("dialog").click("model-delete-confirm", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert!(!alpha_path.exists());
            assert!(beta_path.exists());
            let names: Vec<String> = app
                .read(cx)
                .local_models
                .iter()
                .map(|m| m.filename.to_string())
                .collect();
            assert_eq!(names, vec!["beta.gguf"]);
        })
        .unwrap();
    }

    fn seed_backend_dir(app_data_dir: &Path, id: &str) -> PathBuf {
        let dir = app_data_dir.join("backends").join(id);
        std::fs::create_dir_all(&dir).expect("create backend fixture dir");
        std::fs::write(dir.join(backend::release_mgr::server_exe_name()), b"exe")
            .expect("write dummy server exe");
        dir
    }

    #[gpui_kit::test]
    fn releases_installed_versions_list_activate_refresh_and_uninstall(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("releases-installed");
        let (window, app) = open_test_app_with_size(cx, &dirs, size(px(1160.), px(1200.)));
        cx.update_window(window, |_, window, cx| {
            window.click("nav-releases", cx);
            window.render_frame(cx);
            assert!(window.try_find("releases-installed-empty").is_some());

            seed_backend_dir(&dirs.app_data_dir, "b5000-vulkan");
            seed_backend_dir(&dirs.app_data_dir, "b5001-cuda");
            window.click("refresh-installed-vers", cx);
            window.render_frame(cx);
            assert!(window.try_find("releases-installed-empty").is_none());
            assert_eq!(app.read(cx).installed_versions.len(), 2);

            let second_id = app.read(cx).installed_versions[1].id.clone();
            let second_ver = app.read(cx).installed_versions[1].version.clone();
            let second_backend = app.read(cx).installed_versions[1].backend.clone();

            window.click(("set-ver-active", 1usize), cx);
            window.render_frame(cx);
            assert_eq!(app.read(cx).app_settings.active_version, second_id);
            assert_eq!(
                window.find(("installed-ver-row", 1usize)).label(),
                Some(format!("{second_ver} {second_backend} (Active)").as_str())
            );

            window.click(("rm-ver", 0usize), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            assert!(window.try_find("backend-uninstall-confirm").is_some());
            window.within("dialog").click("close", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(app.read(cx).installed_versions.len(), 2);
            assert!(
                dirs.app_data_dir
                    .join("backends")
                    .join("b5000-vulkan")
                    .exists()
            );
            assert!(
                dirs.app_data_dir
                    .join("backends")
                    .join("b5001-cuda")
                    .exists()
            );

            window.click(("rm-ver", 0usize), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            window
                .within("dialog")
                .click("backend-uninstall-confirm", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let removed_id = app
                .read(cx)
                .installed_versions
                .iter()
                .map(|v| v.id.clone())
                .collect::<Vec<_>>();
            assert_eq!(removed_id.len(), 1);
            let _ = dirs.app_data_dir.join("backends").join(&removed_id[0]);
            let first_dir = if removed_id[0] == "b5000-vulkan" {
                dirs.app_data_dir.join("backends").join("b5001-cuda")
            } else {
                dirs.app_data_dir.join("backends").join("b5000-vulkan")
            };
            assert!(!first_dir.exists());

            window.click("uninstall-all-vers", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            assert!(window.try_find("backend-uninstall-all-confirm").is_some());
            window
                .within("dialog")
                .click("backend-uninstall-all-confirm", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert!(app.read(cx).installed_versions.is_empty());
            assert!(window.try_find("releases-installed-empty").is_some());
            assert!(
                !dirs
                    .app_data_dir
                    .join("backends")
                    .join("b5000-vulkan")
                    .exists()
            );
            assert!(
                !dirs
                    .app_data_dir
                    .join("backends")
                    .join("b5001-cuda")
                    .exists()
            );
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn releases_available_table_states_variants_and_activation_persistence(
        cx: &mut TestAppContext,
    ) {
        let dirs = TestDirs::new("releases-available");
        seed_backend_dir(&dirs.app_data_dir, "b5000-cuda");
        seed_backend_dir(&dirs.app_data_dir, "b5001-vulkan");

        let (window, app) = open_test_app_with_size(cx, &dirs, size(px(1280.), px(1200.)));
        cx.update_window(window, |_, window, cx| {
            window.click("nav-releases", cx);
            window.render_frame(cx);
            assert!(window.try_find("releases-empty-guidance").is_some());
            assert_eq!(
                window.find("check-releases-btn").label(),
                Some("Check Releases")
            );
            assert_ne!(window.find("check-releases-btn").disabled(), Some(true));

            app.update(cx, |app, cx| {
                app.releases_loading = true;
                cx.notify();
            });
            window.render_frame(cx);
            assert_eq!(
                window.find("check-releases-btn").label(),
                Some("Checking...")
            );
            assert_eq!(window.find("check-releases-btn").disabled(), Some(true));

            app.update(cx, |app, cx| {
                app.releases_loading = false;
                app.app_settings.active_version = "b5000-cuda".into();
                app.refresh_versions();

                let variant_items = vec![SharedString::from("vulkan"), SharedString::from("cuda")];
                let target_select = cx.new(|cx| {
                    SelectState::new(
                        gpui_kit::component::select::SearchableVec::new(variant_items),
                        Some(IndexPath::default().row(0)),
                        window,
                        cx,
                    )
                });
                let sub = cx.subscribe(&target_select, |this, _, event: &SelectEvent<_>, cx| {
                    if let SelectEvent::Confirm(Some(val)) = event
                        && let Some(entry) = this.releases.get_mut(2)
                    {
                        entry.selected_variant = val.to_string();
                        cx.notify();
                    }
                });
                app._subscriptions.push(sub);

                app.releases = vec![
                    ReleaseEntry {
                        tag: "b5000".into(),
                        title: "Release 5000".into(),
                        date: "2026-01-01".into(),
                        target: "cuda".into(),
                        installed: true,
                        raw: None,
                        target_select: None,
                        selected_variant: "cuda".into(),
                    },
                    ReleaseEntry {
                        tag: "b5001".into(),
                        title: "Release 5001".into(),
                        date: "2026-01-02".into(),
                        target: "vulkan".into(),
                        installed: true,
                        raw: None,
                        target_select: None,
                        selected_variant: "vulkan".into(),
                    },
                    ReleaseEntry {
                        tag: "b5002".into(),
                        title: "Release 5002".into(),
                        date: "2026-01-03".into(),
                        target: "vulkan".into(),
                        installed: false,
                        raw: None,
                        target_select: Some(target_select),
                        selected_variant: "vulkan".into(),
                    },
                ];
                app.active_download = Some(backend::models_mgr::DownloadProgress {
                    filename: "b5002 (vulkan)".into(),
                    downloaded: 10,
                    total: 100,
                    percentage: 10.0,
                    speed_bps: 1.0,
                    status: "Downloading".into(),
                });
                cx.notify();
            });
            window.render_frame(cx);

            assert!(window.try_find("releases-empty-guidance").is_none());
            assert_eq!(
                window.find(("release-row", 0usize)).label(),
                Some("b5000 Release 5000 2026-01-01 cuda")
            );
            assert_eq!(
                window.find(("rel-current-badge", 0usize)).label(),
                Some("Current")
            );
            assert_eq!(
                window.find(("rel-set-current", 1usize)).label(),
                Some("Set Current")
            );
            assert_eq!(
                window.find(("install-rel", 2usize)).label(),
                Some("Install")
            );
            assert_eq!(window.find(("install-rel", 2usize)).disabled(), Some(true));

            let select_entity = app.read(cx).releases[2]
                .target_select
                .clone()
                .expect("target select");
            select_entity.update(cx, |sel, cx| {
                sel.set_selected_index(Some(IndexPath::default().row(1)), window, cx);
                cx.emit(SelectEvent::Confirm(Some(SharedString::from("cuda"))));
            });
            window.render_frame(cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(app.read(cx).releases[2].selected_variant, "cuda");
            assert_eq!(
                window.find(("release-row", 2usize)).label(),
                Some("b5002 Release 5002 2026-01-03 cuda")
            );

            window.click(("rel-set-current", 1usize), cx);
            window.render_frame(cx);
            assert_eq!(app.read(cx).app_settings.active_version, "b5001-vulkan");
            let saved = backend::settings::load_settings(&dirs.bootstrap_dir);
            assert_eq!(saved.settings.active_version, "b5001-vulkan");

            let (inactive_ix, inactive_id) = app
                .read(cx)
                .installed_versions
                .iter()
                .enumerate()
                .find(|(_, v)| !v.active)
                .map(|(idx, v)| (idx, v.id.clone()))
                .expect("inactive installed version");
            window.click(("set-ver-active", inactive_ix), cx);
            window.render_frame(cx);
            assert_eq!(app.read(cx).app_settings.active_version, inactive_id);
            let saved_again = backend::settings::load_settings(&dirs.bootstrap_dir);
            assert_eq!(saved_again.settings.active_version, inactive_id);
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn settings_version_update_phases_and_auto_update_persistence(cx: &mut TestAppContext) {
        use backend::updater::{AvailableUpdate, UpdateAsset, UpdatePhase, Version};

        let dirs = TestDirs::new("settings-updates");
        let (window, app) = open_test_app_with_size(cx, &dirs, size(px(1160.), px(1200.)));
        cx.update_window(window, |_, window, cx| {
            window.click("nav-settings", cx);
            window.render_frame(cx);

            let expected_version = format!(
                "{} {}",
                backend::updater::APP_DISPLAY_NAME,
                backend::updater::current_version()
            );
            assert_eq!(
                window.find("settings-version-line").label(),
                Some(expected_version.as_str())
            );
            if !cfg!(target_os = "windows") || cfg!(debug_assertions) {
                assert!(window.try_find("settings-platform-note").is_some());
            }

            let supported = backend::updater::updates_supported();
            let valid_update = AvailableUpdate {
                version: Version::parse("9.9.9").expect("valid version"),
                tag: "v9.9.9".into(),
                release_url: "https://example.invalid/releases/v9.9.9".into(),
                asset: UpdateAsset {
                    name: "llama-manager-windows.zip".into(),
                    size: 1024,
                    download_url: "https://example.invalid/app.zip".into(),
                    digest: Some(format!("sha256:{}", "a".repeat(64))),
                },
            };
            let missing_digest_update = AvailableUpdate {
                asset: UpdateAsset {
                    digest: None,
                    ..valid_update.asset.clone()
                },
                ..valid_update.clone()
            };
            let malformed_digest_update = AvailableUpdate {
                asset: UpdateAsset {
                    digest: Some("sha256:not-a-hash".into()),
                    ..valid_update.asset.clone()
                },
                ..valid_update.clone()
            };

            let phases: Vec<(UpdatePhase, Option<&str>, bool)> = vec![
                (UpdatePhase::Idle, None, false),
                (UpdatePhase::Checking, None, false),
                (UpdatePhase::UpToDate, Some("You are up to date."), false),
                (
                    UpdatePhase::Available(valid_update),
                    Some("Update v9.9.9 is available."),
                    false,
                ),
                (
                    UpdatePhase::Available(missing_digest_update),
                    Some("Update v9.9.9 is available. This release publishes no SHA-256 digest, so the download cannot be verified."),
                    false,
                ),
                (
                    UpdatePhase::Available(malformed_digest_update),
                    Some("Update v9.9.9 is available. The published SHA-256 digest is malformed, so installation will be rejected."),
                    false,
                ),
                (
                    UpdatePhase::Downloading {
                        version: "v9.9.9".into(),
                        percent: 42,
                    },
                    Some("Downloading v9.9.9 (42%)…"),
                    false,
                ),
                (
                    UpdatePhase::Staged {
                        version: "v9.9.9".into(),
                    },
                    Some("Update v9.9.9 is ready. Restart to apply it."),
                    false,
                ),
                (
                    UpdatePhase::Error {
                        message: "Network timeout".into(),
                        release_url: Some("https://example.invalid/releases/v9.9.9".into()),
                    },
                    Some("Network timeout"),
                    true,
                ),
            ];

            for (phase, expected_status, expect_release_link) in phases {
                let expected_action =
                    backend::updater::primary_action(&phase, app.read(cx).app_settings.auto_update);
                let expected_disabled = !supported || expected_action.is_disabled();
                app.update(cx, |app, cx| {
                    app.update_state.phase = phase;
                    cx.notify();
                });
                window.render_frame(cx);
                assert_eq!(
                    window.find("updates-primary-action").label(),
                    Some(expected_action.label()).as_deref()
                );
                assert_eq!(
                    window.find("updates-primary-action").disabled() == Some(true),
                    expected_disabled
                );
                assert_eq!(
                    window
                        .try_find("settings-update-status")
                        .and_then(|el| el.label().map(str::to_string))
                        .as_deref(),
                    expected_status
                );
                assert_eq!(
                    window.try_find("updates-open-release-page").is_some(),
                    expect_release_link
                );
            }

            let initial = app.read(cx).app_settings.auto_update;
            window.click("settings-auto-update", cx);
            window.render_frame(cx);
            assert_eq!(app.read(cx).app_settings.auto_update, !initial);
            let persisted = backend::settings::load_settings(&dirs.bootstrap_dir);
            assert_eq!(persisted.settings.auto_update, !initial);
        })
        .unwrap();
    }

    fn open_logs_window(
        cx: &mut TestAppContext,
        dirs: &TestDirs,
        seed: impl FnOnce(&mut LlamaManagerApp),
    ) -> (AnyWindowHandle, Entity<LlamaManagerApp>) {
        let (window, app) = open_test_app(cx, dirs);
        app.update(cx, |app, cx| {
            app.active_tab = Tab::Logs;
            seed(app);
            cx.notify();
        });
        (window, app)
    }

    fn seed_log_lines(app: &mut LlamaManagerApp, lines: &[(LogSource, &str)]) {
        let mut store = app.log_store.lock().expect("log store");
        store.clear(LogSegment::All);
        for (index, (source, raw)) in lines.iter().enumerate() {
            store.append_at(
                source.clone(),
                *raw,
                std::time::UNIX_EPOCH + std::time::Duration::from_secs(index as u64),
            );
        }
    }

    fn server_source(id: u64, name: &str, port: u16) -> LogSource {
        LogSource::Server(InstanceSnapshot {
            id,
            name: name.to_string(),
            port,
        })
    }

    fn visible_row_labels(window: &Window) -> Vec<String> {
        window
            .find_all_by_role(Role::ListItem)
            .into_iter()
            .filter(|row| row.visible())
            .filter_map(|row| row.label().map(str::to_string))
            .collect()
    }

    fn label_of(window: &Window, id: &'static str) -> Option<String> {
        window
            .try_find(id)
            .and_then(|element| element.label().map(str::to_string))
    }

    #[gpui_kit::test]
    fn logs_segments_switch_lines_and_update_counts(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("logs-segments");
        let (window, _app) = open_logs_window(cx, &dirs, |app| {
            seed_log_lines(
                app,
                &[
                    (LogSource::App, "[info] app one"),
                    (LogSource::App, "[error] app two"),
                    (
                        server_source(1, "ModelA", 8080),
                        "0.00.001.000 I srv  server one",
                    ),
                ],
            );
        });
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(label_of(window, "logs-seg-all").as_deref(), Some("All 3"));
            assert_eq!(label_of(window, "logs-seg-app").as_deref(), Some("App 2"));
            assert_eq!(
                label_of(window, "logs-seg-server").as_deref(),
                Some("Server 1")
            );
            assert_eq!(
                label_of(window, "logs-footer").as_deref(),
                Some("Showing 3 of 3 lines")
            );
            assert_eq!(
                visible_row_labels(window),
                vec!["app one", "app two", "server one"]
            );

            window.click("logs-seg-app", cx);
            assert_eq!(visible_row_labels(window), vec!["app one", "app two"]);
            assert_eq!(
                label_of(window, "logs-footer").as_deref(),
                Some("Showing 2 of 3 lines")
            );

            window.click("logs-seg-server", cx);
            assert_eq!(visible_row_labels(window), vec!["server one"]);
            assert_eq!(
                label_of(window, "logs-footer").as_deref(),
                Some("Showing 1 of 3 lines")
            );
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn logs_search_filters_case_insensitively_and_reports_zero_matches(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("logs-search");
        let (window, app) = open_logs_window(cx, &dirs, |app| {
            seed_log_lines(
                app,
                &[
                    (LogSource::App, "[info] Model loaded"),
                    (LogSource::App, "[error] Model failed"),
                    (server_source(1, "ModelA", 8080), "context ready"),
                ],
            );
        });
        let search_id = app.read_with(cx, |app, _| ("input", app.log_search.entity_id()));
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click(search_id, cx);
            window.input("MODEL", cx);
            assert_eq!(
                visible_row_labels(window),
                vec!["Model loaded", "Model failed"]
            );
            assert_eq!(
                label_of(window, "logs-footer").as_deref(),
                Some("Showing 2 of 3 lines")
            );

            window.press("ctrl-a", cx);
            window.input("failed", cx);
            assert_eq!(visible_row_labels(window), vec!["Model failed"]);

            window.press("ctrl-a", cx);
            window.input("no such text", cx);
            assert!(visible_row_labels(window).is_empty());
            assert_eq!(
                label_of(window, "logs-empty").as_deref(),
                Some("No lines match the current filters.")
            );
            assert_eq!(
                label_of(window, "logs-footer").as_deref(),
                Some("Showing 0 of 3 lines")
            );
            assert!(window.try_find("logs-go-overview").is_none());
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn logs_level_filter_narrows_lines_and_shows_no_match_state(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("logs-level");
        let (window, app) = open_logs_window(cx, &dirs, |app| {
            seed_log_lines(
                app,
                &[
                    (LogSource::App, "[info] note"),
                    (LogSource::App, "[warn] careful"),
                    (
                        server_source(1, "ModelA", 8080),
                        "0.00.002.000 I srv  plain output",
                    ),
                ],
            );
        });
        let level_id = app.read_with(cx, |app, _| ("select", app.log_level_select.entity_id()));
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.within(level_id).click("input", cx);
            window.press("down", cx);
            window.press("enter", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(visible_row_labels(window), vec!["careful"]);
            window.within(level_id).click("input", cx);
            window.press("down", cx);
            window.press("enter", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert!(visible_row_labels(window).is_empty());
            assert_eq!(
                label_of(window, "logs-empty").as_deref(),
                Some("No lines match the current filters.")
            );
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn logs_empty_states_show_guidance_and_overview_cta(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("logs-empty");
        let (window, app) = open_logs_window(cx, &dirs, |app| seed_log_lines(app, &[]));
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(
                label_of(window, "logs-empty").as_deref(),
                Some("No lines match the current filters.")
            );

            window.click("logs-seg-app", cx);
            assert_eq!(
                label_of(window, "logs-empty").as_deref(),
                Some("No application messages yet.")
            );
            assert!(window.try_find("logs-go-overview").is_none());

            window.click("logs-seg-server", cx);
            assert_eq!(
                label_of(window, "logs-empty").as_deref(),
                Some(
                    "No server output yet. Start a server on the Overview page to see its output here."
                )
            );
            window.click("logs-go-overview", cx);
            assert_eq!(app.read(cx).active_tab, Tab::Overview);
            assert_eq!(
                window.find("topbar-title").label(),
                Some(Tab::Overview.title())
            );
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn logs_copy_writes_filtered_lines_and_disables_on_empty_segment(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("logs-copy");
        let (window, app) = open_logs_window(cx, &dirs, |app| {
            seed_log_lines(
                app,
                &[
                    (LogSource::App, "[info] first app line"),
                    (LogSource::App, "[error] second app line"),
                ],
            );
        });
        let search_id = app.read_with(cx, |app, _| ("input", app.log_search.entity_id()));
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click("logs-copy", cx);
            assert_eq!(
                cx.read_from_clipboard()
                    .and_then(|item| item.text())
                    .as_deref(),
                Some("[info] first app line\n[error] second app line")
            );

            window.click(search_id, cx);
            window.input("second", cx);
            window.click("logs-copy", cx);
            assert_eq!(
                cx.read_from_clipboard()
                    .and_then(|item| item.text())
                    .as_deref(),
                Some("[error] second app line")
            );

            window.click("logs-seg-server", cx);
            assert_eq!(window.find("logs-copy").disabled(), Some(true));
            assert_eq!(window.find("logs-clear").disabled(), Some(true));
            assert_eq!(
                label_of(window, "logs-footer").as_deref(),
                Some("Showing 0 of 2 lines")
            );
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn logs_clear_scopes_and_confirms_server_clear(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("logs-clear");
        let (window, app) = open_logs_window(cx, &dirs, |app| {
            seed_log_lines(
                app,
                &[
                    (LogSource::App, "[info] app line"),
                    (
                        server_source(1, "ModelA", 8080),
                        "0.00.001.000 I srv  server line",
                    ),
                ],
            );
        });
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click("logs-seg-server", cx);
            window.click("logs-clear", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            assert!(window.try_find("logs-clear-server-confirm").is_some());
            window.within("dialog").click("close", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            assert!(window.try_find("logs-clear-server-confirm").is_none());
            assert_eq!(label_of(window, "logs-seg-all").as_deref(), Some("All 2"));
            assert_eq!(
                label_of(window, "logs-seg-server").as_deref(),
                Some("Server 1")
            );

            window.click("logs-clear", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            window
                .within("dialog")
                .click("logs-clear-server-confirm", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(label_of(window, "logs-seg-all").as_deref(), Some("All 1"));
            assert_eq!(
                label_of(window, "logs-seg-server").as_deref(),
                Some("Server 0")
            );
            assert_eq!(window.find("logs-clear").disabled(), Some(true));
            assert!(visible_row_labels(window).is_empty());

            window.click("logs-seg-app", cx);
            window.click("logs-clear", cx);
            assert_eq!(label_of(window, "logs-seg-all").as_deref(), Some("All 0"));
        })
        .unwrap();

        app.update(cx, |app, cx| {
            seed_log_lines(
                app,
                &[
                    (LogSource::App, "[info] again"),
                    (
                        server_source(2, "ModelB", 8081),
                        "0.00.003.000 I srv  again server",
                    ),
                ],
            );
            cx.notify();
        });
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click("logs-seg-all", cx);
            window.click("logs-clear", cx);
            assert_eq!(label_of(window, "logs-seg-all").as_deref(), Some("All 0"));
        })
        .unwrap();
    }

    fn seeded_model(dirs: &TestDirs, filename: &str) -> LocalModel {
        LocalModel {
            filename: filename.into(),
            path: dirs.models_dir.join(filename).to_string_lossy().to_string(),
            quant: "Q4_K_M".into(),
            size: "4.0 GB".into(),
            is_active: true,
            is_external: false,
        }
    }

    fn open_settings(
        cx: &mut TestAppContext,
        dirs: &TestDirs,
        default_model: &str,
        models: Vec<LocalModel>,
    ) -> (AnyWindowHandle, Entity<LlamaManagerApp>) {
        let (window, app) = open_test_app(cx, dirs);
        cx.update_window(window, |_, window, cx| {
            app.update(cx, |app, cx| {
                app.app_settings.default_model = default_model.into();
                app.local_models = models;
                app.sync_select_models(window, cx);
                cx.notify();
            });
        })
        .unwrap();
        (window, app)
    }

    #[gpui_kit::test]
    fn settings_shows_default_model_and_directories(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("settings-default-model");
        let models_dir = dirs.models_dir.to_string_lossy().to_string();
        let data_dir = dirs.app_data_dir.to_string_lossy().to_string();
        let (window, _app) = open_settings(
            cx,
            &dirs,
            "seeded-model.gguf",
            vec![seeded_model(&dirs, "seeded-model.gguf")],
        );
        cx.update_window(window, |_, window, cx| {
            window.click("nav-settings", cx);
            window.render_frame(cx);

            let selects = window.find_all_by_role(Role::ComboBox);
            assert_eq!(selects.len(), 1);
            assert_eq!(selects[0].value(), Some("seeded-model.gguf"));
            assert!(!selects[0].disabled().unwrap_or(false));

            assert!(
                window.try_find("settings-default-model-missing").is_none(),
                "a default model present on disk must not warn"
            );

            let inputs = window.find_all_by_role(Role::TextInput);
            let input_values: Vec<&str> = inputs
                .iter()
                .filter_map(|element| element.value())
                .collect();
            assert!(input_values.contains(&models_dir.as_str()));
            assert!(input_values.contains(&data_dir.as_str()));

            for id in [
                "browse-models-dir",
                "open-models-dir",
                "browse-appdata-dir",
                "open-appdata-dir",
            ] {
                let control = window.find(id);
                assert_eq!(control.role(), Some(Role::Button), "{id} role");
                assert!(!control.disabled().unwrap_or(false), "{id} is enabled");
            }
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn settings_warns_when_default_model_is_missing(cx: &mut TestAppContext) {
        let dirs = TestDirs::new("settings-missing-model");
        let (window, _app) = open_settings(
            cx,
            &dirs,
            "gone.gguf",
            vec![seeded_model(&dirs, "other-model.gguf")],
        );
        cx.update_window(window, |_, window, cx| {
            window.click("nav-settings", cx);
            window.render_frame(cx);

            let selects = window.find_all_by_role(Role::ComboBox);
            assert_eq!(selects.len(), 1);
            assert_eq!(selects[0].value(), Some("gone.gguf (missing)"));

            assert_eq!(
                window.find("settings-default-model-missing").label(),
                Some(
                    "\"gone.gguf\" is missing from disk. It stays as the startup default until you choose another model."
                )
            );
        })
        .unwrap();
    }
}
