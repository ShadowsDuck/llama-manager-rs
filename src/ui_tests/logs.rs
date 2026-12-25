use super::harness::{TestDirs, open_test_app};
use crate::LlamaManagerApp;
use crate::backend::log_store::{InstanceSnapshot, LogQuery, LogSegment, LogSource};
use crate::models::Tab;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{AnyWindowHandle, AppContext as _, Entity, Role, TestAppContext, Window};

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
        assert!(window.try_find(full_id.clone()).is_none());

        window.click(toggle_id.clone(), cx);
        let toggle = window.find(toggle_id.clone());
        assert_eq!(toggle.label(), Some("Hide command"));
        assert_eq!(window.find(full_id.clone()).label(), Some(full_command));

        window.click(toggle_id.clone(), cx);
        let toggle = window.find(toggle_id);
        assert_eq!(toggle.label(), Some("Show command"));
        assert!(window.try_find(full_id).is_none());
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
        assert_eq!(window.find("logs-save").label(), Some("Save"));
        window.click("logs-copy", cx);
        window.render_frame(cx);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("[info] first app line\n[error] second app line")
        );

        window.click(search_id, cx);
        window.input("second", cx);
        window.render_frame(cx);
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
        assert_eq!(label_of(window, "logs-seg-all").as_deref(), Some("All 0"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn logs_instance_filter_scopes_rows_disables_on_app_and_resets_after_clear(
    cx: &mut TestAppContext,
) {
    let dirs = TestDirs::new("logs-instance-filter");
    let (window, app) = open_logs_window(cx, &dirs, |_| {});
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let selects = window.find_all_by_role(Role::ComboBox);
        assert_eq!(selects.len(), 2);
        assert_eq!(selects[0].disabled(), Some(true));
        assert_eq!(selects[0].value(), Some("All instances"));
    })
    .unwrap();

    app.update(cx, |app, cx| {
        super::harness::seed_instance(
            app,
            2,
            "C:/ui-test/ModelA.gguf",
            crate::models::RuntimePhase::Ready,
        );
        seed_log_lines(
            app,
            &[
                (LogSource::App, "[info] app line"),
                (
                    server_source(1, "ModelA", 8080),
                    "0.00.001.000 I srv  old model a",
                ),
                (
                    server_source(2, "ModelA", 8080),
                    "0.00.002.000 I srv  new model a",
                ),
            ],
        );
        cx.notify();
    });
    let instance_id = app.read_with(cx, |app, _| ("select", app.log_instance_select.entity_id()));
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let selects = window.find_all_by_role(Role::ComboBox);
        assert_ne!(selects[0].disabled(), Some(true));
        let options = app.read(cx).log_instance_options.clone();
        assert_eq!(options.len(), 3);
        assert_eq!(options[0].1.as_ref(), "All instances");
        assert_eq!(options[1].1.as_ref(), ":8080 ModelA #2");
        assert_eq!(options[2].1.as_ref(), ":8080 ModelA #1 (stopped)");

        window.within(instance_id).click("input", cx);
        window.press("down", cx);
        window.press("down", cx);
        window.press("enter", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(app.read(cx).log_instance_filter, Some(1));
        assert_eq!(label_of(window, "logs-seg-all").as_deref(), Some("All 3"));
        assert_eq!(
            label_of(window, "logs-seg-server").as_deref(),
            Some("Server 2")
        );
        assert_eq!(
            label_of(window, "logs-footer").as_deref(),
            Some("Showing 2 of 3 lines")
        );
        let rows = visible_row_labels(window);
        assert!(rows.iter().any(|row| row.contains("app line")));
        assert!(rows.iter().any(|row| row.contains("old model a")));
        assert!(!rows.iter().any(|row| row.contains("new model a")));

        window.click("logs-seg-app", cx);
        let selects = window.find_all_by_role(Role::ComboBox);
        assert_eq!(selects.len(), 1);
        assert_eq!(app.read(cx).log_instance_filter, Some(1));

        window.click("logs-seg-server", cx);
        let selects = window.find_all_by_role(Role::ComboBox);
        assert_ne!(selects[0].disabled(), Some(true));
        let rows = visible_row_labels(window);
        assert_eq!(rows.len(), 1);
        assert!(rows[0].contains("old model a"));

        window.click("logs-clear", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.render_frame(cx);
        assert!(window.try_find("logs-clear-server-confirm").is_some());
        window
            .within("dialog")
            .click("logs-clear-server-confirm", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(app.read(cx).log_instance_filter, None);
        assert_eq!(label_of(window, "logs-seg-all").as_deref(), Some("All 2"));
        assert_eq!(
            label_of(window, "logs-seg-server").as_deref(),
            Some("Server 1")
        );
        let rows = visible_row_labels(window);
        assert_eq!(rows.len(), 1);
        assert!(rows[0].contains("new model a"));
    })
    .unwrap();
}
