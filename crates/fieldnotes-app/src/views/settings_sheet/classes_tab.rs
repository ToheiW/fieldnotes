use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Disableable, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::theme::{FontSize, Palette, Radius, Spacing};
use crate::views::app_shell::AppShell;

use super::{field_label, section_label};

pub(super) fn render_classes_tab(shell: &AppShell, cx: &mut Context<AppShell>) -> impl IntoElement {
    let active_id = shell.state.active_class_id;
    let classes = shell.state.classes.clone();
    let name_empty = shell.class_name_input.read(cx).value().trim().is_empty();
    let year_empty = shell.class_year_input.read(cx).value().trim().is_empty();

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
                .child(section_label("Create Academic-Year Class"))
                .child(
                    h_flex()
                        .gap(Spacing::SM)
                        .items_end()
                        .child(
                            v_flex()
                                .flex_1()
                                .gap(Spacing::XS)
                                .child(field_label("Class Name"))
                                .child(Input::new(&shell.class_name_input)),
                        )
                        .child(
                            v_flex()
                                .w(px(130.0))
                                .gap(Spacing::XS)
                                .child(field_label("Academic Year"))
                                .child(Input::new(&shell.class_year_input)),
                        )
                        .child(
                            Button::new("create-class-submit")
                                .primary()
                                .small()
                                .label("Add")
                                .disabled(name_empty || year_empty)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.submit_create_class(window, cx);
                                })),
                        ),
                ),
        )
        .child(
            v_flex()
                .gap(Spacing::SM)
                .child(section_label("Classes"))
                .when(classes.is_empty(), |this| {
                    this.child(
                        div()
                            .text_size(FontSize::SM)
                            .text_color(Palette::text_muted())
                            .child("No Classes yet — create your first academic-year Class above."),
                    )
                })
                .children(classes.into_iter().map(|class| {
                    let id = class.id;
                    let is_selected = active_id == Some(id);
                    let is_archived = class.archived;
                    h_flex()
                        .w_full()
                        .px(Spacing::MD)
                        .py(Spacing::SM)
                        .rounded(Radius::MD)
                        .bg(if is_selected {
                            Palette::accent_soft()
                        } else {
                            Palette::surface()
                        })
                        .border_1()
                        .border_color(Palette::border())
                        .justify_between()
                        .items_center()
                        .child(
                            v_flex()
                                .child(
                                    div()
                                        .text_size(FontSize::BASE)
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(if is_archived {
                                            Palette::text_muted()
                                        } else {
                                            Palette::text_primary()
                                        })
                                        .child(format!("{} · {}", class.name, class.academic_year)),
                                )
                                .when(is_archived, |this| {
                                    this.child(
                                        div()
                                            .text_size(FontSize::XS)
                                            .text_color(Palette::text_muted())
                                            .child("Archived"),
                                    )
                                }),
                        )
                        .child(
                            h_flex()
                                .gap(Spacing::XS)
                                .items_center()
                                .when(is_selected, |this| {
                                    this.child(
                                        div()
                                            .px(Spacing::SM)
                                            .py(px(2.0))
                                            .rounded(Radius::PILL)
                                            .bg(Palette::surface())
                                            .border_1()
                                            .border_color(Palette::accent())
                                            .text_size(FontSize::XS)
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(Palette::accent())
                                            .child("Active"),
                                    )
                                })
                                .when(!is_archived && !is_selected, |this| {
                                    this.child(
                                        Button::new(("switch-class", id.get() as usize))
                                            .ghost()
                                            .xsmall()
                                            .label("Switch")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.switch_class(id, cx);
                                            })),
                                    )
                                })
                                .child(
                                    Button::new(("archive-class", id.get() as usize))
                                        .ghost()
                                        .xsmall()
                                        .label(if is_archived { "Restore" } else { "Archive" })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.toggle_archive_class(id, !is_archived, cx);
                                        })),
                                ),
                        )
                })),
        )
}
