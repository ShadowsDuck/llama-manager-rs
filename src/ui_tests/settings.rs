use super::harness::{TestDirs, open_test_app, open_test_app_with_size};
use crate::{LlamaManagerApp, LocalModel, backend};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{AnyWindowHandle, AppContext as _, Entity, Role, TestAppContext, px, size};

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

        assert_eq!(
            window.find("settings-models-dir-path").label(),
            Some(models_dir.as_str())
        );
        assert_eq!(
            window.find("settings-appdata-dir-path").label(),
            Some(data_dir.as_str())
        );
        assert!(window.try_find("settings-file-path").is_some());

        for id in [
            "copy-models-dir",
            "browse-models-dir",
            "open-models-dir",
            "copy-appdata-dir",
            "browse-appdata-dir",
            "open-appdata-dir",
        ] {
            let control = window.find(id);
            assert_eq!(control.role(), Some(Role::Button), "{id} role");
            assert!(!control.disabled().unwrap_or(false), "{id} is enabled");
        }
        assert_eq!(window.find("browse-models-dir").label(), Some("Browse"));
        assert_eq!(window.find("browse-appdata-dir").label(), Some("Browse"));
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
