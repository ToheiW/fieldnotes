use fieldnotes_core::{DomainTag, InboxItem, Student, StudentId};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Icon, IconName, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::state::InboxTriageState;
use crate::theme::{FontSize, Palette, Radius, Spacing, semantic_pill_colors};
use crate::views::app_shell::AppShell;
use crate::views::components::{date_choice_picker, toggle_pill};

pub(super) fn render_triage_panel(
    shell: &AppShell,
    item: &InboxItem,
    triage: &InboxTriageState,
    students: &[Student],
    domain_tags: &[DomainTag],
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let Some(draft) = triage.active_draft().cloned() else {
        return div().into_any_element();
    };
    let draft_count = triage.drafts().len();
    let active_idx = triage.active_draft_index;
    let reduced_motion = shell.motion.reduced_motion;
    let error = triage.error.clone();
    let live_text = shell.triage_text_input.read(cx).value().to_string();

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
                        .child("Original Inbox Item"),
                )
                .child(
                    div()
                        .w_full()
                        .text_size(FontSize::SM)
                        .line_height(relative(1.5))
                        .text_color(Palette::text_secondary())
                        .child(item.raw_text.clone()),
                ),
        )
        .when_some(error, |this, err| {
            this.child(
                h_flex()
                    .w_full()
                    .px(Spacing::MD)
                    .py(Spacing::SM)
                    .gap(Spacing::SM)
                    .items_center()
                    .rounded(Radius::SM)
                    .bg(Palette::danger_soft())
                    .border_1()
                    .border_color(Palette::danger())
                    .child(
                        Icon::new(IconName::CircleAlert)
                            .small()
                            .text_color(Palette::danger()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_color(Palette::danger())
                            .text_size(FontSize::SM)
                            .child(err),
                    ),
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
                    let is_ready = triage.is_draft_ready(idx, &live_text, students);
                    let mut tab = h_flex()
                        .id(SharedString::from(format!("triage-tab-{idx}")))
                        .gap(Spacing::XS)
                        .items_center()
                        .px(Spacing::SM)
                        .py(Spacing::XS)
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
                            .border_color(Palette::accent())
                            .hover(|s| s.border_color(Palette::accent_hover()));
                    } else {
                        tab = tab
                            .bg(Palette::surface())
                            .text_color(Palette::text_secondary())
                            .border_color(Palette::border())
                            .hover(|s| {
                                s.bg(Palette::surface_hover())
                                    .border_color(Palette::border_strong())
                            });
                    }
                    tab.child(if is_ready {
                        Icon::new(IconName::Check)
                            .xsmall()
                            .text_color(Palette::accent())
                            .into_any_element()
                    } else {
                        div()
                            .w(px(6.0))
                            .h(px(6.0))
                            .rounded(Radius::PILL)
                            .bg(Palette::border_strong())
                            .into_any_element()
                    })
                    .child(format!("Observation {}", idx + 1))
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
        .child(
            v_flex()
                .w_full()
                .gap(Spacing::XS)
                .child(triage_field_label("Observation Text"))
                .child(Input::new(&shell.triage_text_input).cleanable(true)),
        )
        .child(
            v_flex()
                .w_full()
                .gap(Spacing::XS)
                .child(triage_field_label("Students"))
                .child(render_triage_student_chips(
                    students,
                    &draft.student_ids,
                    cx,
                )),
        )
        .child(
            v_flex()
                .w_full()
                .gap(Spacing::XS)
                .child(triage_field_label("Domain Tags"))
                .child(render_triage_tag_chips(domain_tags, &draft.tags, cx)),
        )
        .child(
            h_flex()
                .w_full()
                .gap(Spacing::SM)
                .items_center()
                .child(toggle_pill(
                    "triage-toggle-quote",
                    "Quote",
                    draft.is_quote,
                    reduced_motion,
                    cx.listener(|this, _, _, cx| {
                        if let Some(t) = this.state.triaging_inbox.as_mut()
                            && let Some(d) = t.active_draft_mut()
                        {
                            d.is_quote = !d.is_quote;
                            cx.notify();
                        }
                    }),
                ))
                .child(toggle_pill(
                    "triage-toggle-milestone",
                    "Milestone",
                    draft.is_milestone,
                    reduced_motion,
                    cx.listener(|this, _, _, cx| {
                        if let Some(t) = this.state.triaging_inbox.as_mut()
                            && let Some(d) = t.active_draft_mut()
                        {
                            d.is_milestone = !d.is_milestone;
                            cx.notify();
                        }
                    }),
                ))
                .child(toggle_pill(
                    "triage-toggle-starred",
                    "Starred",
                    draft.starred,
                    reduced_motion,
                    cx.listener(|this, _, _, cx| {
                        if let Some(t) = this.state.triaging_inbox.as_mut()
                            && let Some(d) = t.active_draft_mut()
                        {
                            d.starred = !d.starred;
                            cx.notify();
                        }
                    }),
                )),
        )
        .child(
            v_flex()
                .w_full()
                .gap(Spacing::XS)
                .child(triage_field_label("Context / Location (optional)"))
                .child(Input::new(&shell.triage_context_input)),
        )
        .child(date_choice_picker(
            "triage-date",
            draft.date_choice,
            &shell.triage_custom_date_input,
            reduced_motion,
            |this, choice, _| {
                if let Some(t) = this.state.triaging_inbox.as_mut() {
                    t.clear_error();
                    if let Some(d) = t.active_draft_mut() {
                        d.date_choice = choice;
                    }
                }
            },
            cx,
        ))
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
        .into_any_element()
}

fn triage_field_label(label: &'static str) -> impl IntoElement {
    div()
        .text_size(FontSize::XS)
        .font_weight(FontWeight::MEDIUM)
        .text_color(Palette::text_secondary())
        .child(label)
}

fn render_triage_student_chips(
    students: &[Student],
    selected: &[StudentId],
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    if students.is_empty() {
        return div()
            .text_size(FontSize::XS)
            .text_color(Palette::text_muted())
            .child("No active Students in this Class yet — add Students in Settings first.")
            .into_any_element();
    }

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
                        t.clear_error();
                        if let Some(d) = t.active_draft_mut() {
                            d.toggle_student(id);
                        }
                        cx.notify();
                    }
                }));
            if is_selected {
                chip = chip
                    .bg(bg)
                    .text_color(fg)
                    .border_color(Palette::accent())
                    .hover(|s| s.border_color(Palette::accent_hover()));
            } else {
                chip = chip
                    .bg(Palette::surface_subtle())
                    .text_color(Palette::text_secondary())
                    .border_color(Palette::border())
                    .hover(|s| {
                        s.bg(Palette::surface_hover())
                            .border_color(Palette::border_strong())
                    });
            }
            chip.child(student.short_name.clone())
        }))
        .into_any_element()
}

fn render_triage_tag_chips(
    domain_tags: &[DomainTag],
    selected: &[String],
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    if domain_tags.is_empty() {
        return div()
            .text_size(FontSize::XS)
            .text_color(Palette::text_muted())
            .child("No Domain Tags yet — type #tag in the text to create one.")
            .into_any_element();
    }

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
                        t.clear_error();
                        if let Some(d) = t.active_draft_mut() {
                            d.toggle_tag(&name);
                        }
                        cx.notify();
                    }
                }));
            if is_selected {
                chip = chip
                    .bg(bg)
                    .text_color(fg)
                    .border_color(Palette::accent())
                    .hover(|s| s.border_color(Palette::accent_hover()));
            } else {
                chip = chip
                    .bg(Palette::surface())
                    .text_color(Palette::text_secondary())
                    .border_color(Palette::border())
                    .hover(|s| {
                        s.bg(Palette::surface_hover())
                            .border_color(Palette::border_strong())
                    });
            }
            chip.child(format!("#{}", tag.name))
        }))
        .into_any_element()
}
