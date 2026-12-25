use super::harness::{TestDirs, open_test_app, open_test_app_with_size, seed_instance, tiny_model};
use crate::backend;
use crate::models::{RuntimePhase, Tab};
use gpui_kit::component::IndexPath;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, TestAppContext, px, size};

#[gpui_kit::test]
fn overview_start_without_model_is_disabled_and_does_not_launch(cx: &mut TestAppContext) {
    let dirs = TestDirs::new("overview-no-model");
    let (window, app) = open_test_app(cx, &dirs);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("launcher-start").disabled(), Some(true));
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
        window.click("launcher-start", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.render_frame(cx);
        assert!(window.try_find("lan-bind-confirm").is_some());
        assert!(app.read(cx).lan_start_pending);
        assert!(app.read(cx).supervisor.is_empty());
        window.within("dialog").click("close", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(!app.read(cx).lan_start_pending);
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
