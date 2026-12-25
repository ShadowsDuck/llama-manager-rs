use std::cmp::Ordering;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::component::{
    Disableable as _, Icon, Sizable as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    table::{ColumnSort, TableHead},
};
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, WeakEntity, div, prelude::FluentBuilder as _, px,
};

use crate::LlamaManagerApp;
use crate::ui::theme::text_secondary;

impl LlamaManagerApp {
    pub(super) fn table_sort_head(
        &self,
        label: &'static str,
        col: usize,
        width: Option<Pixels>,
        target: SortTarget,
        cx: &Context<Self>,
    ) -> TableHead {
        let disabled = self.models_loading;
        let (sort_col, sort) = match target {
            SortTarget::Models => self
                .models_table
                .as_ref()
                .map(|delegate| (delegate.sort_col, delegate.sort))
                .unwrap_or((0, ColumnSort::Default)),
            SortTarget::Profiles => self
                .profiles_table
                .as_ref()
                .map(|delegate| (delegate.sort_col, delegate.sort))
                .unwrap_or((0, ColumnSort::Default)),
        };
        let indicator = if sort_col == col {
            match sort {
                ColumnSort::Ascending => Some(LucideIcon::ChevronUp),
                ColumnSort::Descending => Some(LucideIcon::ChevronDown),
                ColumnSort::Default => None,
            }
        } else {
            None
        };
        TableHead::new()
            .px(px(0.))
            .py(px(0.))
            .when(width.is_some(), |head| {
                head.w(width.unwrap()).min_w(width.unwrap())
            })
            .child(
                h_flex()
                    .id(match target {
                        SortTarget::Models => ("models-sort-head", col),
                        SortTarget::Profiles => ("profiles-sort-head", col),
                    })
                    .role(Role::Button)
                    .aria_label(format!("Sort by {label}"))
                    .test_support()
                    .w_full()
                    .h_full()
                    .px(px(8.))
                    .py(px(8.))
                    .items_center()
                    .gap(px(4.))
                    .when(!disabled, |head| head.cursor_pointer())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.models_loading {
                            return;
                        }
                        match target {
                            SortTarget::Models => {
                                if let Some(delegate) = &mut this.models_table {
                                    delegate.toggle_sort(col);
                                }
                            }
                            SortTarget::Profiles => {
                                if let Some(delegate) = &mut this.profiles_table {
                                    delegate.toggle_sort(col);
                                }
                            }
                        }
                        cx.notify();
                    }))
                    .child(div().text_xs().font_semibold().child(label))
                    .when_some(indicator, |this, icon| this.child(Icon::new(icon).xsmall())),
            )
    }

    pub fn sync_models_table(&mut self, cx: &mut Context<Self>) {
        let query = self.models_search.read(cx).value().trim().to_lowercase();
        let rows: Vec<ModelRow> = self
            .local_models
            .iter()
            .filter(|model| {
                query.is_empty()
                    || model.filename.to_lowercase().contains(&query)
                    || model.quant.to_lowercase().contains(&query)
            })
            .map(|model| ModelRow {
                path: model.path.clone(),
                filename: model.filename.to_string(),
                quant: model.quant.to_string(),
                size: model.size.to_string(),
                is_external: model.is_external,
                status: self.model_status_label(&model.path),
            })
            .collect();

        self.hovered_model_cells
            .retain(|(p, _)| p.starts_with("profile:") || rows.iter().any(|r| &r.path == p));
        if let Some(delegate) = &mut self.models_table
            && delegate.rows() != rows.as_slice()
        {
            delegate.set_rows(rows);
            cx.notify();
        }
    }

    pub fn sync_profiles_table(&mut self, cx: &mut Context<Self>) {
        let profile_ids: Vec<String> = self
            .model_profiles()
            .map(|set| set.profiles.iter().map(|p| p.id.clone()).collect())
            .unwrap_or_default();
        self.hovered_model_cells
            .retain(|(key, _)| match key.strip_prefix("profile:") {
                Some(id) => profile_ids.iter().any(|p| p == id),
                None => true,
            });
        let query = self.profiles_search.read(cx).value().trim().to_lowercase();
        let rows: Vec<ProfileRow> = match (self.selected_model(), self.model_profiles()) {
            (Some(_), Some(set)) => set
                .profiles
                .iter()
                .filter(|p| query.is_empty() || p.name.to_lowercase().contains(&query))
                .map(|p| {
                    let cfg = &p.config;
                    ProfileRow {
                        id: p.id.clone(),
                        name: p.name.clone(),
                        port: if cfg.port == 0 {
                            "auto".to_string()
                        } else {
                            cfg.port.to_string()
                        },
                        context: if cfg.context_size <= 0 {
                            "Auto".to_string()
                        } else {
                            cfg.context_size.to_string()
                        },
                        gpu: if cfg.execution_mode == "cpu" || cfg.gpu_layers <= 0 {
                            "CPU only".to_string()
                        } else if cfg.execution_mode == "gpu"
                            && cfg.gpu_layers >= crate::backend::server::GPU_LAYERS_ALL_THRESHOLD
                        {
                            "Auto".to_string()
                        } else {
                            format!("Manual · {}", cfg.gpu_layers.max(0))
                        },
                        is_default: p.is_default,
                        is_active: p.id == set.active_id,
                    }
                })
                .collect(),
            _ => Vec::new(),
        };

        if let Some(delegate) = &mut self.profiles_table
            && delegate.rows() != rows.as_slice()
        {
            delegate.set_rows(rows);
        }
    }
}

// ---------------------------------------------------------------------------
// Model catalog table
// ---------------------------------------------------------------------------

/// One row of the Models table. The row set is rebuilt by
/// `LlamaManagerApp::sync_models_table` whenever the catalog, the search text
/// or the run status changes.
#[derive(Clone, PartialEq)]
pub struct ModelRow {
    pub path: String,
    pub filename: String,
    pub quant: String,
    pub size: String,
    pub is_external: bool,
    pub status: String,
}

pub struct TableDelegate<Row> {
    pub(super) app: Option<WeakEntity<LlamaManagerApp>>,
    base: Vec<Row>,
    rows: Vec<Row>,
    sort_col: usize,
    sort: ColumnSort,
    compare: fn(usize, &Row, &Row) -> Ordering,
}

pub type ModelsTableDelegate = TableDelegate<ModelRow>;
pub type ProfilesTableDelegate = TableDelegate<ProfileRow>;

impl<Row> TableDelegate<Row>
where
    Row: Clone,
{
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn set_rows(&mut self, rows: Vec<Row>) {
        self.base = rows;
        self.rows = self.base.clone();
        self.apply_sort();
    }

    fn apply_sort(&mut self) {
        let mut rows = self.base.clone();
        let col = self.sort_col;
        let compare = self.compare;
        match self.sort {
            ColumnSort::Ascending => rows.sort_by(|a, b| compare(col, a, b)),
            ColumnSort::Descending => rows.sort_by(|a, b| compare(col, b, a)),
            ColumnSort::Default => {}
        }
        self.rows = rows;
    }

    pub fn toggle_sort(&mut self, col: usize) {
        if self.sort_col == col {
            self.sort = match self.sort {
                ColumnSort::Ascending => ColumnSort::Descending,
                ColumnSort::Descending => ColumnSort::Default,
                ColumnSort::Default => ColumnSort::Ascending,
            };
        } else {
            self.sort_col = col;
            self.sort = ColumnSort::Ascending;
        }
        self.apply_sort();
    }
}

impl TableDelegate<ModelRow> {
    pub fn new(app: WeakEntity<LlamaManagerApp>) -> Self {
        Self {
            app: Some(app),
            base: Vec::new(),
            rows: Vec::new(),
            sort_col: 0,
            sort: ColumnSort::Default,
            compare: compare_rows,
        }
    }
}

impl TableDelegate<ProfileRow> {
    pub fn new() -> Self {
        Self {
            app: None,
            base: Vec::new(),
            rows: Vec::new(),
            sort_col: 0,
            sort: ColumnSort::Default,
            compare: compare_profile_rows,
        }
    }
}

/// Row actions for the Models table: remove model.
pub(super) fn models_actions_cell(
    weak: WeakEntity<LlamaManagerApp>,
    row: &ModelRow,
    row_ix: usize,
    disabled: bool,
    cx: &Context<LlamaManagerApp>,
) -> impl IntoElement {
    let delete_path = row.path.clone();
    let delete_name = row.filename.clone();
    let is_external = row.is_external;
    h_flex()
        .id(("model-row-actions", row_ix))
        .size_full()
        .px(px(8.))
        .py(px(2.))
        .items_center()
        .justify_end()
        .gap(px(2.))
        .on_hover(cx.listener({
            let path = row.path.clone();
            move |this, hovered, _, cx| {
                if *hovered {
                    this.hovered_model_cells.insert((path.clone(), 4));
                } else {
                    this.hovered_model_cells.remove(&(path.clone(), 4));
                }
                cx.notify();
            }
        }))
        .child(
            crate::ui::btn_disableable(("row-delete", row_ix), disabled)
                .xsmall()
                .ghost()
                .icon(LucideIcon::Trash)
                .tooltip("Remove this model")
                .on_click({
                    move |_, window, cx| {
                        let _ = weak.update(cx, |app, cx| {
                            app.confirm_delete_model(
                                &delete_path,
                                &delete_name,
                                is_external,
                                window,
                                cx,
                            );
                        });
                    }
                }),
        )
}

pub(super) fn profiles_actions_cell(
    row: &ProfileRow,
    row_ix: usize,
    disabled: bool,
    cx: &Context<LlamaManagerApp>,
) -> impl IntoElement {
    let rename_id = row.id.clone();
    let delete_id = row.id.clone();
    let delete_name = row.name.clone();
    let hover_key = format!("profile:{}", row.id);
    h_flex()
        .id(("profile-actions", row_ix))
        .size_full()
        .px(px(8.))
        .py(px(2.))
        .items_center()
        .justify_end()
        .gap(px(2.))
        .on_hover(cx.listener({
            let key = hover_key.clone();
            move |this, hovered, _, cx| {
                if *hovered {
                    this.hovered_model_cells.insert((key.clone(), 4));
                } else {
                    this.hovered_model_cells.remove(&(key.clone(), 4));
                }
                cx.notify();
            }
        }))
        .when(!row.is_default, |flex| {
            flex.child(
                Button::new(("profile-rename", row_ix))
                    .xsmall()
                    .ghost()
                    .cursor_pointer()
                    .disabled(disabled)
                    .icon(LucideIcon::Pencil)
                    .tooltip("Rename profile")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if this.models_loading {
                            return;
                        }
                        this.open_rename_profile_dialog(&rename_id, window, cx);
                    })),
            )
            .child(
                Button::new(("profile-delete", row_ix))
                    .xsmall()
                    .ghost()
                    .cursor_pointer()
                    .disabled(disabled)
                    .icon(LucideIcon::Trash)
                    .tooltip("Delete profile")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if this.models_loading {
                            return;
                        }
                        this.confirm_delete_model_profile(&delete_id, &delete_name, window, cx);
                    })),
            )
        })
}

#[derive(Clone, PartialEq)]
pub struct ProfileRow {
    pub id: String,
    pub name: String,
    pub port: String,
    pub context: String,
    pub gpu: String,
    pub is_default: bool,
    pub is_active: bool,
}

fn compare_profile_rows(col: usize, a: &ProfileRow, b: &ProfileRow) -> Ordering {
    let (x, y) = match col {
        1 => (a.port.as_str(), b.port.as_str()),
        2 => (a.context.as_str(), b.context.as_str()),
        3 => (a.gpu.as_str(), b.gpu.as_str()),
        _ => (a.name.as_str(), b.name.as_str()),
    };
    match (x.parse::<i64>(), y.parse::<i64>()) {
        (Ok(p), Ok(q)) => p.cmp(&q),
        _ => x.to_lowercase().cmp(&y.to_lowercase()),
    }
}

fn size_gb(size: &str) -> f64 {
    let lower = size.to_ascii_lowercase();
    let number: String = lower
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let value = number.parse::<f64>().unwrap_or(0.0);
    if lower.contains("tb") {
        value * 1024.0
    } else if lower.contains("gb") {
        value
    } else if lower.contains("mb") {
        value / 1024.0
    } else {
        value
    }
}

fn compare_rows(col: usize, a: &ModelRow, b: &ModelRow) -> Ordering {
    match col {
        0 => a.filename.to_lowercase().cmp(&b.filename.to_lowercase()),
        1 => a.quant.to_lowercase().cmp(&b.quant.to_lowercase()),
        2 => size_gb(&a.size)
            .partial_cmp(&size_gb(&b.size))
            .unwrap_or(Ordering::Equal),
        3 => a.status.to_lowercase().cmp(&b.status.to_lowercase()),
        _ => Ordering::Equal,
    }
}

pub(super) fn mono_cell(text: impl Into<SharedString>) -> gpui_kit::Div {
    div()
        .min_w_0()
        .truncate()
        .font_family("Consolas")
        .text_xs()
        .text_color(text_secondary())
        .child(text.into())
}

#[derive(Clone, Copy)]
pub(super) enum SortTarget {
    Models,
    Profiles,
}
