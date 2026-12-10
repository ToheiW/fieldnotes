use fieldnotes_core::{DomainTag, Student, StudentId, parse_quick_capture};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Disableable, Icon, IconName, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::state::{AutocompleteSuggestions, QuickCaptureState, autocomplete_candidates};
use crate::theme::{FontSize, Palette, Radius, Spacing, semantic_pill_colors};
use crate::views::app_shell::AppShell;
use crate::views::components::{date_choice_picker, toggle_pill};

pub fn render_quick_capture_modal(
    shell: &AppShell,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let active_students = shell.state.active_students_owned();
    let domain_tags = shell.state.domain_tags.clone();
    let qc = &shell.state.quick_capture;

    let raw_input = shell.quick_capture_text_input.read(cx).value().to_string();
    let context_input = shell
        .quick_capture_context_input
        .read(cx)
        .value()
        .to_string();
    let parsed = parse_quick_capture(&raw_input, &active_students);
    let suggestions = autocomplete_candidates(&raw_input, &active_students, &domain_tags);

    let is_quote = qc.is_quote;
    let is_milestone = qc.is_milestone;
    let starred = qc.starred;
    let reduced_motion = shell.motion.reduced_motion;
    let date_choice = qc.date_choice;
    let autocomplete_index = qc.autocomplete_index;
    let error = qc.error.clone();
    let selected_ids = qc.selected_student_ids.clone();
    let selected_tag_names = qc.selected_tag_names.clone();
    let merged_tags = qc.merged_tag_names(&parsed.tag_names);
    let has_students = !selected_ids.is_empty() || !parsed.student_ids.is_empty();
    let is_empty_input = raw_input.trim().is_empty();
    let show_unsorted_metadata_callout = !has_students
        && (is_quote
            || is_milestone
            || starred
            || !selected_tag_names.is_empty()
            || !context_input.trim().is_empty());

    div()
        .id("quick-capture-backdrop")
        .absolute()
        .inset_0()
        .bg(Palette::overlay_scrim())
        .flex()
        .items_center()
        .justify_center()
        .on_click(cx.listener(|this, _, _, cx| {
            this.state.close_quick_capture();
            cx.notify();
        }))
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
                // Stop clicks inside the modal from reaching the backdrop dismiss handler.
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    this.handle_quick_capture_key_down(event, window, cx);
                }))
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
                                        .child("Type @Student or #tag · Tab/Enter to autocomplete · ⌘Enter to save"),
                                ),
                        )
                        .child(
                            Button::new("qc-close-btn")
                                .ghost()
                                .small()
                                .icon(Icon::new(IconName::Close).small())
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.close_quick_capture();
                                    cx.notify();
                                })),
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
                .child(Input::new(&shell.quick_capture_text_input).cleanable(true))
                .child(render_autocomplete_bar(suggestions, autocomplete_index, cx))
                .child(render_student_chips(
                    &active_students,
                    &selected_ids,
                    &parsed.student_ids,
                    cx,
                ))
                .child(
                    v_flex()
                        .w_full()
                        .gap(Spacing::MD)
                        .pt(Spacing::SM)
                        .border_t_1()
                        .border_color(Palette::border())
                        .child(render_domain_tag_chips(
                            &domain_tags,
                            &selected_tag_names,
                            &parsed.tag_names,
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
                                    reduced_motion,
                                    cx.listener(|this, _, _, cx| {
                                        this.state.quick_capture.toggle_quote();
                                        cx.notify();
                                    }),
                                ))
                                .child(toggle_pill(
                                    "qc-toggle-milestone",
                                    "Milestone",
                                    is_milestone,
                                    reduced_motion,
                                    cx.listener(|this, _, _, cx| {
                                        this.state.quick_capture.toggle_milestone();
                                        cx.notify();
                                    }),
                                ))
                                .child(toggle_pill(
                                    "qc-toggle-starred",
                                    "Starred",
                                    starred,
                                    reduced_motion,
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
                        .child(date_choice_picker(
                            "qc-date",
                            date_choice,
                            &shell.quick_capture_custom_date_input,
                            reduced_motion,
                            |this, choice, _| {
                                this.state.quick_capture.set_date_choice(choice);
                            },
                            cx,
                        )),
                )
                .when(show_unsorted_metadata_callout, |this| {
                    this.child(
                        h_flex()
                            .w_full()
                            .px(Spacing::MD)
                            .py(Spacing::SM)
                            .gap(Spacing::SM)
                            .items_center()
                            .rounded(Radius::SM)
                            .bg(Palette::milestone_bg())
                            .border_1()
                            .border_color(Palette::quote_border())
                            .child(
                                Icon::new(IconName::Info)
                                    .small()
                                    .text_color(Palette::milestone_fg()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(FontSize::XS)
                                    .text_color(Palette::milestone_fg())
                                    .child("Attach a Student above to keep Domain Tags, Quote, Milestone, Starred, and Context — saving without a Student stores raw text in Unsorted."),
                            ),
                    )
                })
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
                                    "No Student tagged — will save to Unsorted".to_owned()
                                } else if merged_tags.is_empty() {
                                    "Unknown #tags are created automatically".to_owned()
                                } else {
                                    format!("Domain Tags: {}", merged_tags.join(", "))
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
                                        .disabled(is_empty_input)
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
    selected_idx: usize,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    match suggestions {
        AutocompleteSuggestions::None => div().into_any_element(),
        AutocompleteSuggestions::Students(students) => {
            let active_idx = selected_idx.min(students.len().saturating_sub(1));
            h_flex()
                .flex_wrap()
                .gap(Spacing::XS)
                .p(Spacing::SM)
                .rounded(Radius::MD)
                .bg(Palette::surface_subtle())
                .border_1()
                .border_color(Palette::border())
                .children(students.into_iter().enumerate().map(|(idx, student)| {
                    let student_for_click = student.clone();
                    let is_highlighted = idx == active_idx;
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
                        .font_weight(if is_highlighted {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .border_1()
                        .border_color(if is_highlighted {
                            Palette::accent()
                        } else {
                            Palette::transparent()
                        })
                        .hover(move |s| {
                            if is_highlighted {
                                s.border_color(Palette::accent_hover())
                            } else {
                                s.border_color(Palette::border_strong())
                            }
                        })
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
                .into_any_element()
        }
        AutocompleteSuggestions::Tags(tags) => {
            let active_idx = selected_idx.min(tags.len().saturating_sub(1));
            h_flex()
                .flex_wrap()
                .gap(Spacing::XS)
                .p(Spacing::SM)
                .rounded(Radius::MD)
                .bg(Palette::surface_subtle())
                .border_1()
                .border_color(Palette::border())
                .children(tags.into_iter().enumerate().map(|(idx, tag)| {
                    let tag_name = tag.name.clone();
                    let is_highlighted = idx == active_idx;
                    let (bg, fg) = semantic_pill_colors(&tag.color_token);
                    div()
                        .id(SharedString::from(format!("qc-ac-tag-{}", tag.id)))
                        .px(Spacing::SM)
                        .py(px(3.0))
                        .rounded(Radius::PILL)
                        .bg(bg)
                        .text_color(fg)
                        .text_size(FontSize::XS)
                        .font_weight(if is_highlighted {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .border_1()
                        .border_color(if is_highlighted {
                            Palette::accent()
                        } else {
                            Palette::transparent()
                        })
                        .hover(move |s| {
                            if is_highlighted {
                                s.border_color(Palette::accent_hover())
                            } else {
                                s.border_color(Palette::border_strong())
                            }
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.apply_quick_capture_tag_autocomplete(&tag_name, window, cx);
                        }))
                        .child(format!("#{}", tag.name))
                }))
                .into_any_element()
        }
    }
}

fn render_student_chips(
    students: &[Student],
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
        .child(if students.is_empty() {
            div()
                .text_size(FontSize::XS)
                .text_color(Palette::text_muted())
                .child("No active Students yet — notes will save to Unsorted until you add your roster.")
                .into_any_element()
        } else {
            h_flex()
                .flex_wrap()
                .gap(Spacing::XS)
                .children(students.iter().map(|student| {
                    let id = student.id;
                    let is_mentioned = parsed_ids.contains(&id);
                    let is_tapped = selected_ids.contains(&id);
                    let (bg, fg) = semantic_pill_colors(&student.avatar_color);
                    let base = div()
                        .id(SharedString::from(format!("qc-chip-{}", id)))
                        .px(Spacing::SM)
                        .py(Spacing::XS)
                        .rounded(Radius::PILL)
                        .text_size(FontSize::XS)
                        .border_1();

                    if is_mentioned {
                        base.bg(bg)
                            .text_color(fg)
                            .border_color(Palette::accent())
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("@{}", student.short_name))
                            .into_any_element()
                    } else if is_tapped {
                        base.bg(bg)
                            .text_color(fg)
                            .border_color(Palette::accent())
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .hover(|s| s.border_color(Palette::accent_hover()))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.state.quick_capture.toggle_student(id);
                                cx.notify();
                            }))
                            .child(student.short_name.clone())
                            .into_any_element()
                    } else {
                        base.bg(Palette::surface_subtle())
                            .text_color(Palette::text_secondary())
                            .border_color(Palette::border())
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .hover(|s| {
                                s.bg(Palette::surface_hover())
                                    .border_color(Palette::border_strong())
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.state.quick_capture.toggle_student(id);
                                cx.notify();
                            }))
                            .child(student.short_name.clone())
                            .into_any_element()
                    }
                }))
                .into_any_element()
        })
}

fn render_domain_tag_chips(
    domain_tags: &[DomainTag],
    selected_tag_names: &[String],
    parsed_tag_names: &[String],
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let new_parsed_tags = QuickCaptureState::unknown_parsed_tags(parsed_tag_names, domain_tags);

    v_flex()
        .gap(Spacing::XS)
        .child(
            div()
                .text_size(FontSize::XS)
                .font_weight(FontWeight::MEDIUM)
                .text_color(Palette::text_secondary())
                .child("Domain Tags (tap to attach or use #tag)"),
        )
        .child(if domain_tags.is_empty() && new_parsed_tags.is_empty() {
            div()
                .text_size(FontSize::XS)
                .text_color(Palette::text_muted())
                .child("No Domain Tags yet — type #tag to create one on save.")
                .into_any_element()
        } else {
            h_flex()
                .flex_wrap()
                .gap(Spacing::XS)
                .children(domain_tags.iter().map(|tag| {
                    let tag_name = tag.name.clone();
                    let is_parsed = parsed_tag_names
                        .iter()
                        .any(|t| t.eq_ignore_ascii_case(&tag.name));
                    let is_tapped = selected_tag_names
                        .iter()
                        .any(|t| t.eq_ignore_ascii_case(&tag.name));
                    let (bg, fg) = semantic_pill_colors(&tag.color_token);
                    let base = div()
                        .id(SharedString::from(format!("qc-tag-chip-{}", tag.id)))
                        .px(Spacing::SM)
                        .py(Spacing::XS)
                        .rounded(Radius::PILL)
                        .text_size(FontSize::XS)
                        .border_1();

                    if is_parsed {
                        base.bg(bg)
                            .text_color(fg)
                            .border_color(Palette::accent())
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("#{}", tag.name))
                            .into_any_element()
                    } else if is_tapped {
                        base.bg(bg)
                            .text_color(fg)
                            .border_color(Palette::accent())
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .hover(|s| s.border_color(Palette::accent_hover()))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.state.quick_capture.toggle_tag(&tag_name);
                                cx.notify();
                            }))
                            .child(format!("#{}", tag.name))
                            .into_any_element()
                    } else {
                        base.bg(Palette::surface())
                            .text_color(Palette::text_secondary())
                            .border_color(Palette::border())
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .hover(|s| {
                                s.bg(Palette::surface_hover())
                                    .border_color(Palette::border_strong())
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.state.quick_capture.toggle_tag(&tag_name);
                                cx.notify();
                            }))
                            .child(format!("#{}", tag.name))
                            .into_any_element()
                    }
                }))
                .children(new_parsed_tags.into_iter().enumerate().map(|(idx, name)| {
                    div()
                        .id(SharedString::from(format!("qc-new-tag-{idx}")))
                        .px(Spacing::SM)
                        .py(Spacing::XS)
                        .rounded(Radius::PILL)
                        .bg(Palette::accent_soft())
                        .text_color(Palette::accent())
                        .border_1()
                        .border_color(Palette::accent())
                        .text_size(FontSize::XS)
                        .font_weight(FontWeight::MEDIUM)
                        .child(format!("+ #{name}"))
                }))
                .into_any_element()
        })
}
