mod actions;
mod collation_cards;
mod editor_column;
mod evidence_column;
mod roster_column;

use gpui_kit::component::h_flex;
use gpui_kit::*;

use crate::theme::Spacing;
use crate::views::app_shell::AppShell;
use crate::views::report_studio::editor_column::render_editor_column;
use crate::views::report_studio::evidence_column::render_evidence_column;
use crate::views::report_studio::roster_column::render_roster_column;

pub fn render_report_studio(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    h_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .gap(Spacing::LG)
        .items_stretch()
        .child(render_roster_column(shell, cx))
        .child(render_evidence_column(shell, cx))
        .child(render_editor_column(shell, cx))
}
