use gpui_kit::SharedString;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Info,
    Warning,
    Error,
}

#[derive(Clone, Debug)]
pub struct ToastItem {
    pub id: u64,
    pub kind: ToastKind,
    pub title: SharedString,
    pub message: SharedString,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Overview,
    Models,
    Logs,
    Releases,
    Settings,
}

impl Tab {
    pub fn title(self) -> &'static str {
        match self {
            Tab::Overview => "Overview",
            Tab::Models => "Models",
            Tab::Logs => "Console Logs",
            Tab::Releases => "Releases",
            Tab::Settings => "Settings",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RuntimePhase {
    #[default]
    Stopped,
    Starting,
    Loading,
    Ready,
    Stopping,
    Error,
}

impl RuntimePhase {
    pub fn label(self) -> &'static str {
        match self {
            RuntimePhase::Stopped => "Stopped",
            RuntimePhase::Starting => "Starting",
            RuntimePhase::Loading => "Loading model",
            RuntimePhase::Ready => "Ready",
            RuntimePhase::Stopping => "Stopping",
            RuntimePhase::Error => "Error",
        }
    }

    pub fn is_busy(self) -> bool {
        matches!(
            self,
            RuntimePhase::Starting | RuntimePhase::Loading | RuntimePhase::Ready
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExecMode {
    GpuOnly,
    CpuOnly,
    Custom,
}

impl ExecMode {
    pub fn label(self) -> &'static str {
        match self {
            ExecMode::GpuOnly => "GPU Only",
            ExecMode::CpuOnly => "CPU Only",
            ExecMode::Custom => "Custom",
        }
    }
}

#[derive(Clone, Debug)]
pub struct LocalModel {
    pub filename: SharedString,
    pub path: String,
    pub quant: SharedString,
    pub size: SharedString,
    pub is_active: bool,
    pub is_external: bool,
}

impl LocalModel {
    pub fn matches_default(&self, default_model: &str) -> bool {
        self.filename.as_ref() == default_model || self.path == default_model
    }
}

#[derive(Clone, Debug)]
pub struct InstalledVersion {
    pub id: String,
    pub version: SharedString,
    pub variant: String,
    pub backend: SharedString,
    pub path: SharedString,
    pub active: bool,
}

#[derive(Clone, Debug)]
pub struct ReleaseEntry {
    pub tag: SharedString,
    pub title: SharedString,
    pub date: SharedString,
    pub target: SharedString,
    pub installed: bool,
    pub raw: Option<crate::backend::release_mgr::ReleaseInfo>,
    pub target_select: Option<
        gpui_kit::Entity<
            gpui_kit::component::select::SelectState<
                gpui_kit::component::select::SearchableVec<SharedString>,
            >,
        >,
    >,
    pub selected_variant: String,
}

#[derive(Clone, Debug)]
pub struct BackendOption {
    pub id: SharedString,
    pub name: SharedString,
    pub desc: SharedString,
    pub installed: bool,
    pub active: bool,
}

pub fn default_local_models() -> Vec<LocalModel> {
    Vec::new()
}

pub fn default_releases() -> Vec<ReleaseEntry> {
    Vec::new()
}

pub fn default_installed_versions() -> Vec<InstalledVersion> {
    Vec::new()
}

pub fn default_backends() -> Vec<BackendOption> {
    vec![
        BackendOption {
            id: "cuda".into(),
            name: "CUDA 12.4 (NVIDIA)".into(),
            desc: "Hardware-accelerated inference for NVIDIA RTX / GTX GPUs.".into(),
            installed: true,
            active: true,
        },
        BackendOption {
            id: "vulkan".into(),
            name: "Vulkan".into(),
            desc: "Cross-vendor GPU acceleration for AMD, Intel, and NVIDIA.".into(),
            installed: false,
            active: false,
        },
        BackendOption {
            id: "cpu".into(),
            name: "CPU (AVX2 / OpenBLAS)".into(),
            desc: "Fallback host CPU execution with zero GPU VRAM allocation.".into(),
            installed: true,
            active: false,
        },
    ]
}
