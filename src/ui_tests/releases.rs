use super::harness::{TestDirs, open_test_app_with_size};
use crate::backend;
use crate::models::ReleaseEntry;
use gpui_kit::component::IndexPath;
use gpui_kit::component::select::{SelectEvent, SelectState};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, SharedString, TestAppContext, px, size};
use std::path::{Path, PathBuf};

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
fn releases_available_table_states_variants_and_activation_persistence(cx: &mut TestAppContext) {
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
