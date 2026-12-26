use super::harness::{TestDirs, open_test_app, seed_instance};
use crate::backend;
use crate::models::{RuntimePhase, Tab};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, TestAppContext};
use std::sync::atomic::Ordering;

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
        assert!(window.try_find("topbar-stop-all").is_none());
        assert!(app.read(cx).supervisor.is_empty());
    })
    .unwrap();
}

#[gpui_kit::test]
fn models_panel_omits_start_stop_action_bar(cx: &mut TestAppContext) {
    let dirs = TestDirs::new("models-panel-no-action-bar");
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
        assert!(window.try_find("models-start-stop").is_none());
        assert!(window.try_find("models-panel-empty").is_some());

        app.update(cx, |app, cx| {
            app.profile_session
                .select_path(Some("C:/models/alpha.gguf".into()));
            seed_instance(app, 1, "C:/models/alpha.gguf", RuntimePhase::Ready);
            cx.notify();
        });
        window.render_frame(cx);
        assert!(window.try_find("models-start-stop").is_none());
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
        assert_eq!(
            window.find("update-ready-toast-title").label(),
            Some("Update 0.2.0 is ready")
        );
        assert_eq!(
            window.find("update-ready-toast-subtitle").label(),
            Some("Install to apply it.")
        );
        assert_eq!(window.find("dismiss-update-toast").label(), Some("Not now"));
        assert_eq!(window.find("restart-update-toast").label(), Some("Install"));
        assert!(window.try_find("whats-new-update-toast").is_none());
        assert!(!app.read(cx).update_ready_dismissed);

        window.click("dismiss-update-toast", cx);

        assert!(app.read(cx).update_ready_dismissed);
        assert!(window.try_find("dismiss-update-toast").is_none());
    })
    .unwrap();
}

#[gpui_kit::test]
fn post_update_toast_shows_actions_and_dismisses(cx: &mut TestAppContext) {
    let dirs = TestDirs::new("post-update-toast");
    let (window, app) = open_test_app(cx, &dirs);
    app.update(cx, |app, cx| {
        app.post_update_version = Some("v0.2.0".into());
        cx.notify();
    });
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(
            window.find("post-update-toast-title").label(),
            Some("Updated to v0.2.0")
        );
        assert_eq!(
            window.find("post-update-toast-subtitle").label(),
            Some("See what changed in this release.")
        );
        assert_eq!(
            window.find("dismiss-post-update-toast").label(),
            Some("Dismiss")
        );
        assert_eq!(
            window.find("whats-new-update-toast").label(),
            Some("What's new")
        );

        window.click("dismiss-post-update-toast", cx);

        assert!(app.read(cx).post_update_version.is_none());
        assert!(window.try_find("dismiss-post-update-toast").is_none());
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
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.render_frame(cx);
        assert!(window.try_find("stop-all-confirm").is_some());
        window.within("dialog").click("stop-all-confirm", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(app.read(cx).supervisor.is_empty());
        assert_eq!(
            window.find("topbar-status-pill").label(),
            Some("No server running")
        );
        assert!(window.try_find("topbar-stop-all").is_none());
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
