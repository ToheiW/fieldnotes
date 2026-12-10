use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Disableable, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::theme::{FontSize, Palette, Radius, Spacing, TAG_COLOR_TOKENS, semantic_pill_colors};
use crate::views::app_shell::AppShell;
use crate::views::components::color_token_picker;

use super::{field_label, section_label};

pub(super) fn render_domain_tags_tab(
    shell: &AppShell,
    cx: &mut Context<AppShell>,
) -> impl IntoElement {
    let editing_id = shell.state.editing_tag_id;
    let confirming_delete_id = shell.state.confirming_delete_tag_id;
    let selected_color = shell.tag_color_token.clone();
    let tags = shell.state.domain_tags.clone();
    let tag_name_empty = shell.tag_name_input.read(cx).value().trim().is_empty();

    v_flex()
        .gap(Spacing::LG)
        .child(
            v_flex()
                .gap(Spacing::SM)
                .p(Spacing::MD)
                .rounded(Radius::MD)
                .bg(Palette::canvas())
                .border_1()
                .border_color(Palette::border())
                .child(section_label(if editing_id.is_some() {
                    "Edit Domain Tag"
                } else {
                    "Add Domain Tag"
                }))
                .child(
                    h_flex()
                        .gap(Spacing::SM)
                        .items_end()
                        .child(
                            v_flex()
                                .flex_1()
                                .gap(Spacing::XS)
                                .child(field_label("Tag Name"))
                                .child(Input::new(&shell.tag_name_input)),
                        )
                        .child(
                            Button::new("save-tag-btn")
                                .primary()
                                .small()
                                .label(if editing_id.is_some() { "Save" } else { "Add" })
                                .disabled(tag_name_empty)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.submit_tag_form(window, cx);
                                })),
                        )
                        .when(editing_id.is_some(), |this| {
                            this.child(
                                Button::new("cancel-tag-btn")
                                    .ghost()
                                    .small()
                                    .label("Cancel")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.reset_tag_form(window, cx);
                                    })),
                            )
                        }),
                )
                .child(v_flex().gap(Spacing::XS).child(field_label("Color")).child(
                    color_token_picker(
                        "tag-color",
                        TAG_COLOR_TOKENS,
                        &selected_color,
                        |this, token| {
                            this.tag_color_token = token.to_owned();
                        },
                        cx,
                    ),
                )),
        )
        .child(
            v_flex()
                .gap(Spacing::SM)
                .child(section_label("Domain Tags"))
                .when(tags.is_empty(), |this| {
                    this.child(
                        div()
                            .text_size(FontSize::SM)
                            .text_color(Palette::text_muted())
                            .child(
                                "No Domain Tags yet — add one above or type #tag in Quick Note.",
                            ),
                    )
                })
                .children(tags.into_iter().map(|tag| {
                    let id = tag.id;
                    let is_editing = editing_id == Some(id);
                    let is_confirming_delete = confirming_delete_id == Some(id);
                    let (bg, fg) = semantic_pill_colors(&tag.color_token);
                    let tag_for_edit = tag.clone();
                    h_flex()
                        .w_full()
                        .px(Spacing::MD)
                        .py(Spacing::SM)
                        .rounded(Radius::MD)
                        .bg(if is_editing {
                            Palette::accent_soft()
                        } else {
                            Palette::surface()
                        })
                        .border_1()
                        .border_color(if is_editing {
                            Palette::accent()
                        } else {
                            Palette::border()
                        })
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .px(Spacing::SM)
                                .py(px(3.0))
                                .rounded(Radius::PILL)
                                .bg(bg)
                                .text_color(fg)
                                .text_size(FontSize::SM)
                                .font_weight(FontWeight::MEDIUM)
                                .child(tag.name),
                        )
                        .child(if is_confirming_delete {
                            h_flex()
                                .flex_shrink_0()
                                .gap(Spacing::XS)
                                .items_center()
                                .child(
                                    div()
                                        .text_size(FontSize::XS)
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(Palette::danger())
                                        .child("Delete?"),
                                )
                                .child(
                                    Button::new(("confirm-delete-tag", id.get() as usize))
                                        .danger()
                                        .xsmall()
                                        .label("Confirm")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.delete_tag(id, cx);
                                        })),
                                )
                                .child(
                                    Button::new(("cancel-delete-tag", id.get() as usize))
                                        .ghost()
                                        .xsmall()
                                        .label("Cancel")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.state.cancel_delete_tag();
                                            cx.notify();
                                        })),
                                )
                                .into_any_element()
                        } else {
                            h_flex()
                                .flex_shrink_0()
                                .gap(Spacing::XS)
                                .child(
                                    Button::new(("edit-tag", id.get() as usize))
                                        .ghost()
                                        .xsmall()
                                        .label("Edit")
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.begin_edit_tag(&tag_for_edit, window, cx);
                                        })),
                                )
                                .child(
                                    Button::new(("delete-tag", id.get() as usize))
                                        .ghost()
                                        .xsmall()
                                        .label("Delete")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.state.request_delete_tag(id);
                                            cx.notify();
                                        })),
                                )
                                .into_any_element()
                        })
                })),
        )
}
