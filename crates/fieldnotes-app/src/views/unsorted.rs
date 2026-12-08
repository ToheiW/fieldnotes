use fieldnotes_core::{DomainTag, InboxItem, Student};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::state::{
    InboxTriageState, QuickCaptureDateChoice, format_local_time_label, inbox_source_label,
};
use crate::theme::{FontSize, Palette, Radius, Spacing, semantic_pill_colors};
use crate::views::app_shell::AppShell;

pub fn render_unsorted_view(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let items = shell.state.inbox_items.clone();
    let active_students: Vec<Student> =
        shell.state.active_students().into_iter().cloned().collect();
    let domain_tags = shell.state.domain_tags.clone();
    let triaging = shell.state.triaging_inbox.clone();

    v_flex()
        .id("unsorted-inbox-view")
        .flex_1()
        .w_full()
        .max_w(px(760.0))
        .gap(Spacing::LG)
        .overflow_y_scrollbar()
        .child(render_paste_dump_form(shell, cx))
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

fn render_paste_dump_form(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    v_flex()
        .w_full()
        .p(Spacing::LG)
        .gap(Spacing::SM)
        .rounded(Radius::LG)
        .bg(Palette::surface())
        .border_1()
        .border_color(Palette::border())
        .child(
            div()
                .text_size(FontSize::SM)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(Palette::text_primary())
                .child("Quick Paste Dump"),
        )
        .child(
            div()
                .text_size(FontSize::XS)
                .text_color(Palette::text_muted())
                .child("Drop messy phone notes, WeChat snippets, or a voice transcript to triage later."),
        )
        .child(Textarea::new(&shell.unsorted_paste_input))
        .child(
            h_flex()
                .w_full()
                .justify_end()
                .child(
                    Button::new("unsorted-paste-save-btn")
                        .primary()
                        .small()
                        .label("Add to Unsorted")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.submit_unsorted_paste(window, cx);
                        })),
                ),
        )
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

fn render_triage_panel(
    shell: &AppShell,
    item: &InboxItem,
    triage: &InboxTriageState,
    students: &[Student],
    domain_tags: &[DomainTag],
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let draft = triage.active_draft().clone();
    let draft_count = triage.drafts.len();
    let active_idx = triage.active_draft_index;
    let error = triage.error.clone();

    v_flex()
        .w_full()
        .p(Spacing::LG)
        .gap(Spacing::MD)
        .rounded(Radius::LG)
        .bg(Palette::surface())
        .border_1()
        .border_color(Palette::accent())
        .child(
            v_flex()
                .gap(Spacing::XS)
                .p(Spacing::SM)
                .rounded(Radius::SM)
                .bg(Palette::surface_subtle())
                .child(
                    div()
                        .text_size(FontSize::XS)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(Palette::text_muted())
                        .child("Original Unsorted Note"),
                )
                .child(
                    div()
                        .text_size(FontSize::SM)
                        .text_color(Palette::text_secondary())
                        .child(item.raw_text.clone()),
                ),
        )
        .when_some(error, |this, err| {
            this.child(
                div()
                    .w_full()
                    .px(Spacing::MD)
                    .py(Spacing::SM)
                    .rounded(Radius::SM)
                    .bg(Palette::danger_soft())
                    .text_color(Palette::danger())
                    .text_size(FontSize::SM)
                    .child(err),
            )
        })
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .gap(Spacing::XS)
                .items_center()
                .children((0..draft_count).map(|idx| {
                    let is_active = idx == active_idx;
                    let mut tab = div()
                        .id(SharedString::from(format!("triage-tab-{idx}")))
                        .px(Spacing::SM)
                        .py(px(4.0))
                        .rounded(Radius::SM)
                        .cursor_pointer()
                        .text_size(FontSize::XS)
                        .font_weight(FontWeight::MEDIUM)
                        .border_1()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.select_triage_draft(idx, window, cx);
                        }));
                    if is_active {
                        tab = tab
                            .bg(Palette::accent_soft())
                            .text_color(Palette::accent())
                            .border_color(Palette::accent());
                    } else {
                        tab = tab
                            .bg(Palette::surface())
                            .text_color(Palette::text_secondary())
                            .border_color(Palette::border());
                    }
                    tab.child(format!("Observation {}", idx + 1))
                }))
                .child(
                    Button::new("triage-add-split-btn")
                        .ghost()
                        .small()
                        .label("+ Split")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.add_triage_split(window, cx);
                        })),
                )
                .when(draft_count > 1, |this| {
                    this.child(
                        Button::new("triage-remove-split-btn")
                            .ghost()
                            .small()
                            .label("Remove Split")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.remove_triage_split(active_idx, window, cx);
                            })),
                    )
                }),
        )
        .child(Input::new(&shell.triage_text_input).cleanable(true))
        .child(render_triage_student_chips(
            students,
            &draft.student_ids,
            cx,
        ))
        .child(render_triage_tag_chips(domain_tags, &draft.tags, cx))
        .child(
            h_flex()
                .w_full()
                .gap(Spacing::SM)
                .items_center()
                .child(triage_toggle_pill(
                    "triage-toggle-quote",
                    "Quote",
                    draft.is_quote,
                    cx.listener(|this, _, _, cx| {
                        if let Some(t) = this.state.triaging_inbox.as_mut() {
                            let d = t.active_draft_mut();
                            d.is_quote = !d.is_quote;
                            cx.notify();
                        }
                    }),
                ))
                .child(triage_toggle_pill(
                    "triage-toggle-milestone",
                    "Milestone",
                    draft.is_milestone,
                    cx.listener(|this, _, _, cx| {
                        if let Some(t) = this.state.triaging_inbox.as_mut() {
                            let d = t.active_draft_mut();
                            d.is_milestone = !d.is_milestone;
                            cx.notify();
                        }
                    }),
                ))
                .child(triage_toggle_pill(
                    "triage-toggle-starred",
                    "Starred",
                    draft.starred,
                    cx.listener(|this, _, _, cx| {
                        if let Some(t) = this.state.triaging_inbox.as_mut() {
                            let d = t.active_draft_mut();
                            d.starred = !d.starred;
                            cx.notify();
                        }
                    }),
                )),
        )
        .child(Input::new(&shell.triage_context_input))
        .child(render_triage_date_picker(shell, draft.date_choice, cx))
        .child(
            h_flex()
                .w_full()
                .pt(Spacing::SM)
                .justify_end()
                .gap(Spacing::SM)
                .border_t_1()
                .border_color(Palette::border())
                .child(
                    Button::new("triage-cancel-btn")
                        .ghost()
                        .small()
                        .label("Cancel")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.cancel_triage_inbox_item();
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("triage-submit-btn")
                        .primary()
                        .small()
                        .label(if draft_count == 1 {
                            "Create Observation & Resolve".to_owned()
                        } else {
                            format!("Create {draft_count} Observations & Resolve")
                        })
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.submit_triage_inbox_item(window, cx);
                        })),
                ),
        )
}

fn render_triage_student_chips(
    students: &[Student],
    selected: &[fieldnotes_core::StudentId],
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    h_flex()
        .flex_wrap()
        .gap(Spacing::XS)
        .children(students.iter().map(|student| {
            let id = student.id;
            let is_selected = selected.contains(&id);
            let (bg, fg) = semantic_pill_colors(&student.avatar_color);
            let mut chip = div()
                .id(SharedString::from(format!("triage-student-{id}")))
                .px(Spacing::SM)
                .py(px(3.0))
                .rounded(Radius::PILL)
                .cursor_pointer()
                .text_size(FontSize::XS)
                .font_weight(FontWeight::MEDIUM)
                .border_1()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(t) = this.state.triaging_inbox.as_mut() {
                        t.active_draft_mut().toggle_student(id);
                        cx.notify();
                    }
                }));
            if is_selected {
                chip = chip.bg(bg).text_color(fg).border_color(Palette::accent());
            } else {
                chip = chip
                    .bg(Palette::surface_subtle())
                    .text_color(Palette::text_secondary())
                    .border_color(Palette::border());
            }
            chip.child(student.short_name.clone())
        }))
}

fn render_triage_tag_chips(
    domain_tags: &[DomainTag],
    selected: &[String],
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    h_flex()
        .flex_wrap()
        .gap(Spacing::XS)
        .children(domain_tags.iter().map(|tag| {
            let name = tag.name.clone();
            let is_selected = selected.iter().any(|t| t.eq_ignore_ascii_case(&name));
            let (bg, fg) = semantic_pill_colors(&tag.color_token);
            let mut chip = div()
                .id(SharedString::from(format!("triage-tag-{}", tag.id)))
                .px(Spacing::SM)
                .py(px(3.0))
                .rounded(Radius::PILL)
                .cursor_pointer()
                .text_size(FontSize::XS)
                .font_weight(FontWeight::MEDIUM)
                .border_1()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(t) = this.state.triaging_inbox.as_mut() {
                        t.active_draft_mut().toggle_tag(&name);
                        cx.notify();
                    }
                }));
            if is_selected {
                chip = chip.bg(bg).text_color(fg).border_color(Palette::accent());
            } else {
                chip = chip
                    .bg(Palette::surface())
                    .text_color(Palette::text_muted())
                    .border_color(Palette::border());
            }
            chip.child(format!("#{}", tag.name))
        }))
}

fn render_triage_date_picker(
    shell: &AppShell,
    date_choice: QuickCaptureDateChoice,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .gap(Spacing::SM)
        .items_center()
        .child(
            div()
                .text_size(FontSize::XS)
                .font_weight(FontWeight::MEDIUM)
                .text_color(Palette::text_secondary())
                .child("When:"),
        )
        .child(triage_date_pill(
            "triage-date-today",
            "Today",
            date_choice == QuickCaptureDateChoice::Today,
            QuickCaptureDateChoice::Today,
            cx,
        ))
        .child(triage_date_pill(
            "triage-date-yesterday",
            "Yesterday",
            date_choice == QuickCaptureDateChoice::Yesterday,
            QuickCaptureDateChoice::Yesterday,
            cx,
        ))
        .child(triage_date_pill(
            "triage-date-custom",
            "Custom date",
            date_choice == QuickCaptureDateChoice::Custom,
            QuickCaptureDateChoice::Custom,
            cx,
        ))
        .when(date_choice == QuickCaptureDateChoice::Custom, |this| {
            this.child(
                div()
                    .w(px(140.0))
                    .child(Input::new(&shell.triage_custom_date_input)),
            )
        })
}

fn triage_date_pill(
    id: &'static str,
    label: &'static str,
    active: bool,
    choice: QuickCaptureDateChoice,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let mut el = div()
        .id(id)
        .px(Spacing::SM)
        .py(px(4.0))
        .rounded(Radius::SM)
        .cursor_pointer()
        .text_size(FontSize::XS)
        .font_weight(FontWeight::MEDIUM)
        .border_1()
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(t) = this.state.triaging_inbox.as_mut() {
                t.active_draft_mut().date_choice = choice;
                cx.notify();
            }
        }));
    if active {
        el = el
            .bg(Palette::accent_soft())
            .text_color(Palette::accent())
            .border_color(Palette::accent());
    } else {
        el = el
            .bg(Palette::surface())
            .text_color(Palette::text_secondary())
            .border_color(Palette::border());
    }
    el.child(label)
}

fn triage_toggle_pill(
    id: &'static str,
    label: &'static str,
    active: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let mut el = div()
        .id(id)
        .px(Spacing::MD)
        .py(px(4.0))
        .rounded(Radius::PILL)
        .cursor_pointer()
        .text_size(FontSize::XS)
        .font_weight(FontWeight::MEDIUM)
        .border_1()
        .on_click(on_click);
    if active {
        el = el
            .bg(Palette::accent_soft())
            .text_color(Palette::accent())
            .border_color(Palette::accent());
    } else {
        el = el
            .bg(Palette::surface())
            .text_color(Palette::text_secondary())
            .border_color(Palette::border());
    }
    el.child(label)
}
