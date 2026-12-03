use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::{
    ActiveTheme, Sizable as _,
    button::ButtonVariants as _,
    h_flex, v_flex,
};
use gpui_kit::{
    Context, IntoElement, ParentElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::LlamaManagerApp;
use crate::ui::theme::{bg_input, border_subtle, sky_accent};
use crate::ui::{
    accent_badge, metric_box, neutral_badge, success_badge, surface_card, surface_header,
    table_container, table_header_row, table_row,
};

impl LlamaManagerApp {
    pub fn render_releases(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let rel_len = self.releases.len();
        let diag_lines = self.troubleshoot_report.clone();
        let active_ver = self
            .installed_versions
            .iter()
            .find(|v| v.active)
            .cloned()
            .or_else(|| self.installed_versions.first().cloned());
        let active_ver_tag = active_ver
            .as_ref()
            .map(|v| v.version.clone())
            .unwrap_or_else(|| "None".into());
        let active_ver_backend = active_ver
            .as_ref()
            .map(|v| v.backend.clone())
            .unwrap_or_else(|| "Not installed".into());
        let active_ver_path = active_ver
            .as_ref()
            .map(|v| v.path.clone())
            .unwrap_or_else(|| "Install from Official GitHub Releases below".into());

        v_flex()
            .w_full()
            .min_w_0()
            .gap(px(16.))
            .when(!diag_lines.is_empty(), |col| {
                col.child(crate::ui::troubleshoot_report_card(
                    &diag_lines,
                    cx.listener(|this, _, _, cx| {
                        this.troubleshoot_report.clear();
                        cx.notify();
                    }),
                    cx,
                ))
            })
            // 1. Active llama.cpp Installation
            .child(
                surface_card(cx)
                    .child(surface_header(
                        "Active llama.cpp Installation",
                        "Binary status and version currently installed on this system.",
                        LucideIcon::Cpu,
                        Some(
                            h_flex()
                                .flex_wrap()
                                .gap(px(8.))
                                .items_center()
                                .child(
                                    crate::ui::btn("rel-troubleshoot-btn")
                                        .small()
                                        .label("Troubleshoot")
                                        .icon(LucideIcon::Wrench)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.run_troubleshoot_diagnostics(cx);
                                        })),
                                )
                                .child(if self.backend_installed {
                                    success_badge("Installed")
                                } else {
                                    neutral_badge("Not Installed")
                                })
                                .into_any_element(),
                        ),
                        cx,
                    ))
                    .child(
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .gap(px(12.))
                            .child(metric_box(
                                "Installed Version",
                                active_ver_tag,
                                "Latest active runtime",
                                cx,
                            ))
                            .child(metric_box(
                                "Backend Architecture",
                                active_ver_backend,
                                "Hardware acceleration",
                                cx,
                            ))
                            .child(metric_box(
                                "Executable Path",
                                active_ver_path,
                                "Managed binary",
                                cx,
                            )),
                    ),
            )
            // 2. Installed llama.cpp Versions
            .child(
                surface_card(cx)
                    .child(surface_header(
                        "Installed llama.cpp Versions",
                        "Switch between installed builds (set active/current runtime) or remove any of them.",
                        LucideIcon::Layers,
                        Some(
                            h_flex()
                                .flex_wrap()
                                .gap(px(8.))
                                .child(
                                    crate::ui::btn("refresh-installed-vers")
                                        .small()
                                        .label("Refresh")
                                        .icon(LucideIcon::RefreshCw)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.refresh_versions_and_backends();
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    crate::ui::btn("uninstall-all-vers")
                                        .small()
                                        .danger()
                                        .label("Uninstall All")
                                        .icon(LucideIcon::Trash)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            for v in this.installed_versions.clone() {
                                                let _ = crate::backend::release_mgr::uninstall_version(
                                                    &this.app_data_dir,
                                                    &v.id,
                                                );
                                            }
                                            this.app_settings.active_version.clear();
                                            let _ = crate::backend::settings::save_settings(
                                                &this.app_data_dir,
                                                &this.app_settings,
                                            );
                                            this.stop_server(cx);
                                            this.refresh_versions_and_backends();
                                            for r in &mut this.releases {
                                                r.installed = false;
                                            }
                                            cx.notify();
                                        })),
                                )
                                .into_any_element(),
                        ),
                        cx,
                    ))
                    .child(if self.installed_versions.is_empty() {
                        div()
                            .w_full()
                            .p(px(16.))
                            .rounded(px(8.))
                            .bg(bg_input())
                            .border_1()
                            .border_color(border_subtle())
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child("No installed versions found. Install a release below.")
                            .into_any_element()
                    } else {
                        v_flex()
                            .w_full()
                            .gap(px(8.))
                            .children(self.installed_versions.iter().enumerate().map(|(idx, v)| {
                                h_flex()
                                    .w_full()
                                    .p(px(12.))
                                    .justify_between()
                                    .items_center()
                                    .gap(px(8.))
                                    .rounded(px(8.))
                                    .bg(bg_input())
                                    .border_1()
                                    .border_color(if v.active { sky_accent() } else { border_subtle() })
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(2.))
                                            .child(
                                                h_flex()
                                                    .gap(px(8.))
                                                    .items_center()
                                                    .child(div().text_xs().font_semibold().child(v.version.clone()))
                                                    .child(accent_badge(v.backend.clone()))
                                                    .when(v.active, |r| r.child(success_badge("Active"))),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_family("Consolas")
                                                    .text_color(theme.muted_foreground)
                                                    .truncate()
                                                    .child(v.path.clone()),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .gap(px(6.))
                                            .when(!v.active, |r| {
                                                r.child(
                                                    crate::ui::btn(("set-ver-active", idx))
                                                        .small()
                                                        .label("Set Active")
                                                        .on_click(cx.listener(move |this, _, _, cx| {
                                                            if let Some(v) = this.installed_versions.get(idx).cloned() {
                                                                this.app_settings.active_version = v.id;
                                                                this.app_settings.active_backend = v.variant;
                                                                let _ = crate::backend::settings::save_settings(
                                                                    &this.app_data_dir,
                                                                    &this.app_settings,
                                                                );
                                                                this.refresh_versions_and_backends();
                                                            }
                                                            cx.notify();
                                                        })),
                                                )
                                            })
                                            .child(
                                                crate::ui::btn(("rm-ver", idx))
                                                    .small()
                                                    .danger()
                                                    .icon(LucideIcon::Trash)
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        if let Some(v) = this.installed_versions.get(idx).cloned() {
                                                            let _ = crate::backend::release_mgr::uninstall_version(
                                                                &this.app_data_dir,
                                                                &v.id,
                                                            );
                                                            if this.app_settings.active_version == v.id {
                                                                this.app_settings.active_version.clear();
                                                                let _ = crate::backend::settings::save_settings(
                                                                    &this.app_data_dir,
                                                                    &this.app_settings,
                                                                );
                                                            }
                                                            this.refresh_versions_and_backends();
                                                            cx.notify();
                                                        }
                                                    })),
                                            ),
                                    )
                            }))
                            .into_any_element()
                    }),
            )
            // 3. Official GitHub Releases
            .child(
                surface_card(cx)
                    .child(surface_header(
                        "Official GitHub Releases",
                        "Releases from ggml-org/llama.cpp. Select variant and click install.",
                        LucideIcon::Boxes,
                        Some(
                            crate::ui::btn("check-releases-btn")
                                .small()
                                .label(if self.releases_loading { "Checking..." } else { "Check Releases" })
                                .icon(LucideIcon::RefreshCw)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.fetch_releases_async(window, cx);
                                }))
                                .into_any_element(),
                        ),
                        cx,
                    ))
                    .child(
                        table_container(cx)
                            .child(
                                table_header_row(cx)
                                    .child(div().w(px(86.)).child("Release Tag"))
                                    .child(div().flex_1().min_w_0().child("Title"))
                                    .child(div().w(px(95.)).child("Date"))
                                    .child(div().w(px(210.)).child("Target Acceleration"))
                                    .child(div().w(px(148.)).text_right().child("Action")),
                            )
                            .children(self.releases.iter().enumerate().map(|(idx, r)| {
                                let row_variant = r.selected_variant.clone();
                                let row_version_id = format!("{}-{row_variant}", r.tag);
                                let is_active_ver = self.app_settings.active_version == row_version_id;
                                let is_installed_var = self
                                    .installed_versions
                                    .iter()
                                    .any(|iv| iv.id == row_version_id);

                                table_row(idx + 1 == rel_len, cx)
                                    .child(
                                        h_flex()
                                            .w(px(86.))
                                            .items_center()
                                            .child(accent_badge(r.tag.clone())),
                                    )
                                    .child(div().flex_1().min_w_0().truncate().font_medium().child(r.title.clone()))
                                    .child(
                                        div()
                                            .w(px(95.))
                                            .text_color(theme.muted_foreground)
                                            .child(r.date.clone()),
                                    )
                                    .child(
                                        div().w(px(210.)).child(if let Some(sel) = &r.target_select {
                                            crate::ui::clean_select(sel, false, window, cx).into_any_element()
                                        } else {
                                            div()
                                                .truncate()
                                                .text_color(theme.muted_foreground)
                                                .child(r.target.clone())
                                                .into_any_element()
                                        }),
                                    )
                                    .child(
                                        h_flex()
                                            .w(px(148.))
                                            .justify_end()
                                            .gap(px(6.))
                                            .child(if is_installed_var {
                                                h_flex()
                                                    .gap(px(6.))
                                                    .items_center()
                                                    .child(if is_active_ver {
                                                        success_badge("Current").into_any_element()
                                                    } else {
                                                        let vid = row_version_id.clone();
                                                        let var = row_variant.clone();
                                                        crate::ui::btn(("rel-set-current", idx))
                                                            .small()
                                                            .label("Set Current")
                                                            .icon(LucideIcon::Check)
                                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                                this.app_settings.active_version = vid.clone();
                                                                this.app_settings.active_backend = var.clone();
                                                                let _ = crate::backend::settings::save_settings(
                                                                    &this.app_data_dir,
                                                                    &this.app_settings,
                                                                );
                                                                this.refresh_versions_and_backends();
                                                                cx.notify();
                                                            }))
                                                            .into_any_element()
                                                    })
                                                    .child({
                                                        let vid = row_version_id.clone();
                                                        crate::ui::btn(("rel-del", idx))
                                                            .small()
                                                            .danger()
                                                            .icon(LucideIcon::Trash)
                                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                                let _ = crate::backend::release_mgr::uninstall_version(
                                                                    &this.app_data_dir,
                                                                    &vid,
                                                                );
                                                                if this.app_settings.active_version == vid {
                                                                    this.app_settings.active_version.clear();
                                                                    let _ = crate::backend::settings::save_settings(
                                                                        &this.app_data_dir,
                                                                        &this.app_settings,
                                                                    );
                                                                }
                                                                this.refresh_versions_and_backends();
                                                                cx.notify();
                                                            }))
                                                    })
                                                    .into_any_element()
                                            } else {
                                                let raw_rel = r.raw.clone();
                                                let var = row_variant.clone();
                                                let row_busy = self.active_download.as_ref().is_some_and(|d| {
                                                    d.filename == format!("{} ({var})", r.tag)
                                                        || d.filename.contains(r.tag.as_ref())
                                                });
                                                crate::ui::btn_disableable(("install-rel", idx), row_busy)
                                                    .small()
                                                    .primary()
                                                    .label("Install")
                                                    .icon(LucideIcon::Download)
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        if let Some(rel) = raw_rel.clone() {
                                                            this.install_release_async(rel, var.clone(), cx);
                                                        }
                                                    }))
                                                    .into_any_element()
                                            }),
                                    )
                            }))
                            .when(rel_len == 0, |tbl| {
                                tbl.child(
                                    div()
                                        .w_full()
                                        .p(px(18.))
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child("Click 'Check Releases' to load available llama.cpp releases from GitHub."),
                                )
                            }),
                    ),
            )
    }
}
