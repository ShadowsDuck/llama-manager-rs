mod archive;
mod manager;

pub use manager::{
    InstalledVersionInfo, ReconcileRequest, ReleaseInfo, available_variants_for_release,
    download_and_install_release, fetch_github_releases, is_release_installed, reconcile_releases,
    resolve_active_bin_dir, server_exe_name, uninstall_version, variant_dropdown_label,
    variant_from_dropdown_label,
};
