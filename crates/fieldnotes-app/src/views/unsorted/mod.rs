mod paste_form;
mod triage_panel;

use fieldnotes_core::{InboxItem, Student};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Sizable, h_flex, v_flex};
use gpui_kit::*;

use crate::state::{format_local_time_label, inbox_source_label};
use crate::theme::{FontSize, Palette, Radius, Spacing};
use crate::views::app_shell::AppShell;

use self::paste_form::render_paste_form;
use self::triage_panel::render_triage_panel;

pub fn render_unsorted_view(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let items = shell.state.inbox_items.clone();
    let active_students: Vec<Student> = shell.state.active_students_owned();
    let domain_tags = shell.state.domain_tags.clone();
    let triaging = shell.state.triaging_inbox.clone();

    v_flex()
        .id("unsorted-inbox-view")
        .flex_1()
        .w_full()
        .max_w(px(760.0))
        .gap(Spacing::LG)
        .overflow_y_scrollbar()
        .child(render_paste_form(shell, cx))
        .child(if items.is_empty() {
            render_empty_unsorted_card().into_any_element()
        } else {
            v_flex()
                .w_full()
                .gap(Spacing::MD)
                .children(items.iter().map(|item| {
                    let is_triaging = triaging
                        .as_ref()
                        .is_some_and(|t| t.inbox_item_id == item.id);
                    if is_triaging && let Some(triage_state) = triaging.as_ref() {
                        render_triage_panel(
                            shell,
                            item,
                            triage_state,
                            &active_students,
                            &domain_tags,
                            cx,
                        )
                        .into_any_element()
                    } else {
                        render_inbox_item_card(shell, item, cx).into_any_element()
                    }
                }))
                .into_any_element()
        })
}

fn render_empty_unsorted_card() -> impl IntoElement {
    v_flex()
        .w_full()
        .p(Spacing::XL)
        .gap(Spacing::SM)
        .rounded(Radius::LG)
        .bg(Palette::surface())
        .border_1()
        .border_color(Palette::border())
        .child(
            div()
                .text_size(FontSize::BASE)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(Palette::text_primary())
                .child("All caught up — Unsorted is empty"),
        )
        .child(
            div()
                .text_size(FontSize::SM)
                .text_color(Palette::text_secondary())
                .child("Notes saved from ⌘K without a tagged Student or pasted above will wait here until triaged."),
        )
}

fn render_inbox_item_card(
    shell: &AppShell,
    item: &InboxItem,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let item_for_triage = item.clone();
    let item_id = item.id;
    let time_label = format_local_time_label(&item.captured_at, shell.local_offset);
    let source_label = inbox_source_label(item.source);

    v_flex()
        .w_full()
        .p(Spacing::LG)
        .gap(Spacing::SM)
        .rounded(Radius::LG)
        .bg(Palette::surface())
        .border_1()
        .border_color(Palette::border())
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    h_flex()
                        .gap(Spacing::SM)
                        .items_center()
                        .child(
                            div()
                                .px(Spacing::SM)
                                .py(px(2.0))
                                .rounded(Radius::PILL)
                                .bg(Palette::surface_subtle())
                                .text_color(Palette::text_secondary())
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::MEDIUM)
                                .child(source_label),
                        )
                        .child(
                            div()
                                .text_size(FontSize::XS)
                                .text_color(Palette::text_muted())
                                .child(time_label),
                        ),
                )
                .child(
                    h_flex()
                        .gap(Spacing::XS)
                        .child(
                            Button::new(SharedString::from(format!("inbox-triage-{item_id}")))
                                .primary()
                                .small()
                                .label("Triage")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.begin_triage_inbox_item(&item_for_triage, window, cx);
                                })),
                        )
                        .child(
                            Button::new(SharedString::from(format!("inbox-dismiss-{item_id}")))
                                .ghost()
                                .small()
                                .label("Dismiss")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.dismiss_inbox_item(item_id, cx);
                                })),
                        ),
                ),
        )
        .child(
            div()
                .text_size(FontSize::BASE)
                .text_color(Palette::text_primary())
                .child(item.raw_text.clone()),
        )
}
