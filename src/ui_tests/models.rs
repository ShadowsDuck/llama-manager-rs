use super::harness::{TestDirs, open_test_app, open_test_app_with_size};
use crate::{ExecMode, LlamaManagerApp, LocalModel, Tab, backend};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, Entity, Role, TestAppContext, px, size};
use std::path::Path;

fn seed_models(app: &Entity<LlamaManagerApp>, cx: &mut gpui_kit::App, dir: &Path, names: &[&str]) {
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
    backend::profiles::save_model_profiles(&dirs.app_data_dir, Path::new(&model_path), &profiles)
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
    backend::profiles::save_model_profiles(&dirs.app_data_dir, Path::new(&model_path), &profiles)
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
        let memory_heading = window.find("panel-group:Memory");
        assert_eq!(memory_heading.role(), Some(Role::Heading));
        assert_eq!(memory_heading.label(), Some("Memory"));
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
    backend::profiles::save_model_profiles(&dirs.app_data_dir, Path::new(&model_path), &profiles)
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
fn models_panel_helpers_search_autodetect_fit_vram_and_router_shortcut(cx: &mut TestAppContext) {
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
    backend::profiles::save_model_profiles(&dirs.app_data_dir, Path::new(&model_path), &profiles)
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
