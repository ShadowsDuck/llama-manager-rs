mod instance;
mod launch_args;
mod metrics;
mod runtime;
mod supervisor;

#[allow(unused_imports)]
pub use instance::model_display_name;
pub use instance::{
    GpuDevice, LauncherPlan, Profile, ServerInstance, connect_host, list_devices,
    next_port_candidate,
};
#[cfg(test)]
pub use instance::{InstanceLaunch, InstanceLive};
#[allow(unused_imports)]
pub use launch_args::LoraAdapterConfig;
pub use launch_args::{
    GPU_LAYERS_ALL_THRESHOLD, GPU_LAYERS_MAX, ServerConfig, build_server_args, is_lan_bind_host,
};
pub use metrics::test_request;
#[allow(unused_imports)]
pub use metrics::{RuntimeSnapshot, base_url, parse_prometheus};
#[cfg(test)]
pub use runtime::ServerRuntime;
pub use runtime::path_exists;
pub use supervisor::{LaunchWarning, PreflightOutcome, StartOutcome, StartRequest, Supervisor};
