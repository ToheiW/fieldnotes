use fieldnotes_core::{StudentId, parse_quick_capture};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::state::{AutocompleteSuggestions, QuickCaptureDateChoice, autocomplete_candidates};
use crate::theme::{FontSize, Palette, Radius, Spacing, semantic_pill_colors};
use crate::views::app_shell::AppShell;

pub fn render_quick_capture_modal(
    shell: &AppShell,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let active_students: Vec<_> = shell.state.active_students().into_iter().cloned().collect();
    let domain_tags = shell.state.domain_tags.clone();
    let qc = &shell.state.quick_capture;

    let raw_input = shell.quick_capture_text_input.read(cx).value().to_string();
    let parsed = parse_quick_capture(&raw_input, &active_students);
    let suggestions = autocomplete_candidates(&raw_input, &active_students, &domain_tags);

    let is_quote = qc.is_quote;
    let is_milestone = qc.is_milestone;
    let starred = qc.starred;
    let date_choice = qc.date_choice;
    let error = qc.error.clone();
    let selected_ids = qc.selected_student_ids.clone();
    let has_students = !selected_ids.is_empty() || !parsed.student_ids.is_empty();

    div()
        .id("quick-capture-backdrop")
        .absolute()
        .inset_0()
        .bg(Palette::overlay_scrim())
        .flex()
        .items_center()
        .justify_center()
        .child(
            v_flex()
                .id("quick-capture-modal")
                .w(px(600.0))
                .max_w(px(640.0))
                .p(Spacing::XL)
                .gap(Spacing::MD)
                .rounded(Radius::LG)
                .bg(Palette::surface())
                .border_1()
                .border_color(Palette::border_strong())
                .shadow_lg()
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            v_flex()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_size(FontSize::LG)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(Palette::text_primary())
                                        .child("Quick Note"),
                                )
                                .child(
                                    div()
                                        .text_size(FontSize::XS)
                                        .text_color(Palette::text_muted())
                                        .child("Type @Student to tag children and #tag for Domain Tags"),
                                ),
                        )
                        .child(
                            Button::new("qc-close-btn")
                                .ghost()
                                .small()
                                .label("Esc")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.close_quick_capture();
                                    cx.notify();
                                })),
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
                .child(Input::new(&shell.quick_capture_text_input).cleanable(true))
                .child(render_autocomplete_bar(suggestions, cx))
                .child(render_student_chips(
                    &active_students,
                    &selected_ids,
                    &parsed.student_ids,
                    cx,
                ))
                .child(
                    h_flex()
                        .w_full()
                        .gap(Spacing::SM)
                        .items_center()
                        .child(toggle_pill(
                            "qc-toggle-quote",
                            "Quote",
                            is_quote,
                            cx.listener(|this, _, _, cx| {
                                this.state.quick_capture.toggle_quote();
                                cx.notify();
                            }),
                        ))
                        .child(toggle_pill(
                            "qc-toggle-milestone",
                            "Milestone",
                            is_milestone,
                            cx.listener(|this, _, _, cx| {
                                this.state.quick_capture.toggle_milestone();
                                cx.notify();
                            }),
                        ))
                        .child(toggle_pill(
                            "qc-toggle-starred",
                            "Starred",
                            starred,
                            cx.listener(|this, _, _, cx| {
                                this.state.quick_capture.toggle_starred();
                                cx.notify();
                            }),
                        )),
                )
                .child(
                    v_flex()
                        .gap(Spacing::XS)
                        .child(
                            div()
                                .text_size(FontSize::XS)
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(Palette::text_secondary())
                                .child("Context / Location (optional)"),
                        )
                        .child(Input::new(&shell.quick_capture_context_input)),
                )
                .child(render_date_picker(shell, date_choice, cx))
                .child(
                    h_flex()
                        .w_full()
                        .pt(Spacing::SM)
                        .justify_between()
                        .items_center()
                        .border_t_1()
                        .border_color(Palette::border())
                        .child(
                            div()
                                .text_size(FontSize::XS)
                                .text_color(Palette::text_muted())
                                .child(if !has_students {
                                    "No student tagged — will save to Unsorted".to_owned()
                                } else if parsed.tag_names.is_empty() {
                                    "Unknown #tags are created automatically".to_owned()
                                } else {
                                    format!("Tags: {}", parsed.tag_names.join(", "))
                                }),
                        )
                        .child(
                            h_flex()
                                .gap(Spacing::SM)
                                .child(
                                    Button::new("qc-cancel-btn")
                                        .ghost()
                                        .small()
                                        .label("Cancel")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.state.close_quick_capture();
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("qc-save-btn")
                                        .primary()
                                        .small()
                                        .label(if has_students {
                                            "Save Observation"
                                        } else {
                                            "Save to Unsorted"
                                        })
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.submit_quick_capture(window, cx);
                                        })),
                                ),
                        ),
                ),
        )
}

fn render_autocomplete_bar(
    suggestions: AutocompleteSuggestions,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    match suggestions {
        AutocompleteSuggestions::None => div().into_any_element(),
        AutocompleteSuggestions::Students(students) => h_flex()
            .flex_wrap()
            .gap(Spacing::XS)
            .p(Spacing::SM)
            .rounded(Radius::MD)
            .bg(Palette::surface_subtle())
            .border_1()
            .border_color(Palette::border())
            .children(students.into_iter().map(|student| {
                let student_for_click = student.clone();
                let label = match &student.nickname {
                    Some(nick) => format!("@{} ({nick})", student.short_name),
                    None => format!("@{}", student.short_name),
                };
                let (bg, fg) = semantic_pill_colors(&student.avatar_color);
                div()
                    .id(SharedString::from(format!("qc-ac-student-{}", student.id)))
                    .px(Spacing::SM)
                    .py(px(3.0))
                    .rounded(Radius::PILL)
                    .bg(bg)
                    .text_color(fg)
                    .text_size(FontSize::XS)
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.apply_quick_capture_student_autocomplete(
                            &student_for_click,
                            window,
                            cx,
                        );
                    }))
                    .child(label)
            }))
            .into_any_element(),
        AutocompleteSuggestions::Tags(tags) => h_flex()
            .flex_wrap()
            .gap(Spacing::XS)
            .p(Spacing::SM)
            .rounded(Radius::MD)
            .bg(Palette::surface_subtle())
            .border_1()
            .border_color(Palette::border())
            .children(tags.into_iter().map(|tag| {
                let tag_name = tag.name.clone();
                let (bg, fg) = semantic_pill_colors(&tag.color_token);
                div()
                    .id(SharedString::from(format!("qc-ac-tag-{}", tag.id)))
                    .px(Spacing::SM)
                    .py(px(3.0))
                    .rounded(Radius::PILL)
                    .bg(bg)
                    .text_color(fg)
                    .text_size(FontSize::XS)
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.apply_quick_capture_tag_autocomplete(&tag_name, window, cx);
                    }))
                    .child(format!("#{}", tag.name))
            }))
            .into_any_element(),
    }
}

fn render_student_chips(
    students: &[fieldnotes_core::Student],
    selected_ids: &[StudentId],
    parsed_ids: &[StudentId],
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    v_flex()
        .gap(Spacing::XS)
        .child(
            div()
                .text_size(FontSize::XS)
                .font_weight(FontWeight::MEDIUM)
                .text_color(Palette::text_secondary())
                .child("Students (tap to attach or use @mention)"),
        )
        .child(
            h_flex()
                .flex_wrap()
                .gap(Spacing::XS)
                .children(students.iter().map(|student| {
                    let id = student.id;
                    let is_selected = selected_ids.contains(&id) || parsed_ids.contains(&id);
                    let (bg, fg) = semantic_pill_colors(&student.avatar_color);
                    let mut chip = div()
                        .id(SharedString::from(format!("qc-chip-{}", id)))
                        .px(Spacing::SM)
                        .py(px(4.0))
                        .rounded(Radius::PILL)
                        .cursor_pointer()
                        .text_size(FontSize::XS)
                        .font_weight(FontWeight::MEDIUM)
                        .border_1()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state.quick_capture.toggle_student(id);
                            cx.notify();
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
                })),
        )
}

fn render_date_picker(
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
        .child(date_choice_pill(
            "qc-date-today",
            "Today",
            date_choice == QuickCaptureDateChoice::Today,
            QuickCaptureDateChoice::Today,
            cx,
        ))
        .child(date_choice_pill(
            "qc-date-yesterday",
            "Yesterday",
            date_choice == QuickCaptureDateChoice::Yesterday,
            QuickCaptureDateChoice::Yesterday,
            cx,
        ))
        .child(date_choice_pill(
            "qc-date-custom",
            "Custom date",
            date_choice == QuickCaptureDateChoice::Custom,
            QuickCaptureDateChoice::Custom,
            cx,
        ))
        .when(date_choice == QuickCaptureDateChoice::Custom, |this| {
            this.child(
                div()
                    .w(px(140.0))
                    .child(Input::new(&shell.quick_capture_custom_date_input)),
            )
        })
}

fn date_choice_pill(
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
            this.state.quick_capture.set_date_choice(choice);
            cx.notify();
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

fn toggle_pill(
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
