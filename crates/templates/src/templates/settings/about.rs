use fluent_static::Message;
use maud::{Html, html};

use l10n::Messages;
use models::data::Data;

use crate::templates::helpers::{Replace, inject_markup_in_message};

#[allow(clippy::too_many_lines)]
pub fn settings_about(data: &Data, messages: &Messages) -> Html {
    html! {
        div #settings-about class={
            "hidden p-3 md:p-0 md:pr-4"
            @if !data.about.is_check_update { " hidden" }
        } {
            div {
                div class="flex justify-between items-center text-sm" {
                    div {
                        p .font-semibold {
                            (messages.version())
                        }
                        p class="text-sm mt-2" {
                            "v" (env!("CARGO_PKG_VERSION"))
                            @if data.about.is_update_available {
                                " " (messages.update_div_available())
                            } @else {
                                " " (messages.update_div_latest())
                            }
                        }
                        p .text-xs {
                            (messages.update_div_last_checked_at(data.about.last_checked_update_at.to_string()))
                            br;
                            (messages.update_div_last_updated_at(data.about.last_updated_at.to_string()))
                            br;
                            br;
                            @let release_notes = messages.update_div_release_notes();
                            (inject_markup_in_message(
                                &messages.update_div_read_release_notes(release_notes.to_string()),
                                &[(&release_notes, html! {
                                    a class="link" href="https://recipya.musicavis.ca/about/changelog/v1.3.0" target="_blank" {
                                        (release_notes)
                                    }
                                })], &Replace::All))
                        }
                    }
                    div class="flex flex-row self-start" {
                        @if data.about.is_update_available {
                            button class="btn btn-sm" hx-get="/update" hx-swap="none" hx-indicator="#fullscreen-loader" {
                                (messages.action_update())
                            }
                        } @else {
                            img #settings-about-update-check class="htmx-indicator mr-1" src="/public/img/bars.svg" alt=(messages.update_div_checking());
                            button class="btn btn-sm" hx-get="/update/check" hx-target="#settings-about" hx-swap="outerHTML" hx-indicator="#settings-about-update-check" {
                                (messages.update_div_check_for_updates())
                            }
                        }
                    }
                }
            }
            div class="divider m-0" {}
            div class="flex space-x-1" {
                a href="https://app.element.io/#/room/#recipya:matrix.org" target="_blank" {
                    img alt=(messages.action_support()) src="https://img.shields.io/badge/Element-Recipya-blue?logo=element&logoColor=white";
                }
                a href="https://github.com/reaper47/recipya" target="_blank" {
                    img alt="Github repo" src="https://img.shields.io/github/stars/reaper47/recipya-rs?style=social&label=Star on Github";
                }
                a href="https://translate.recipya.ca/" target="_blank" rel="noopener noreferrer" {
                    img alt=(messages.help_improve_translations()) src={ "https://img.shields.io/badge/" (messages.translations()) "-" (messages.help_improve_translations()) "-blue?logo=mozilla&logoColor=white" };
                }
            }
            div class="divider m-0" {}
            div class="flex justify-between items-center text-sm" {
                details .w-full {
                    summary class="font-semibold cursor-default select-none" {
                        (messages.keyboard_shortcuts_title())
                    }
                    div class="grid gap-4 p-2" {
                        (&render_shortcuts_table(&messages.keyboard_shortcuts_title(), &[
                            (&["Ctrl", "Alt", "S"], &messages.keyboard_shortcuts_open_settings_dialog()),
                            (&["Ctrl", "Alt", "N"], &messages.keyboard_shortcuts_create_recipe_manually()),
                            (&["Ctrl", "Alt", "I"], &messages.keyboard_shortcuts_open_import_recipes_dialog()),
                            (&["Ctrl", "Alt", "W"], &messages.keyboard_shortcuts_open_fetch_recipes_dialog()),
                            (&["Ctrl", "Alt", "R"], &messages.keyboard_shortcuts_open_reports_page())
                        ]))
                        (render_shortcuts_table(&messages.keyboard_shortcuts_manual_recipe_form(), &[
                            (&["Ctrl", "S"], &messages.keyboard_shortcuts_save_recipe()),
                        ]))
                        (render_shortcuts_table(&messages.keyboard_shortcuts_edit_recipe_form(), &[
                            (&["Ctrl", "S"], &messages.keyboard_shortcuts_save_recipe()),
                        ]))
                        (render_shortcuts_table(&messages.recipes_page(), &[
                            (&["Ctrl", "A"], &messages.keyboard_shortcuts_select_all_recipes()),
                            (&["Click", "Shift", "Click"], &messages.keyboard_shortcuts_select_range_recipes()),
                        ]))
                        (render_shortcuts_table(&messages.keyboard_shortcuts_view_recipe(), &[
                            (&["Ctrl", "Alt", "D"], &messages.keyboard_shortcuts_duplicate_recipe()),
                            (&["Ctrl", "E"], &messages.keyboard_shortcuts_edit_recipe()),
                            (&["Ctrl", "Shift", "F"], &messages.keyboard_shortcuts_toggle_favourite_recipe()),
                            (&["Ctrl", "P"], &messages.keyboard_shortcuts_print_recipe()),
                            (&["Ctrl", "X"], &messages.keyboard_shortcuts_share_recipe()),
                            (&["Ctrl", "Del"], &messages.keyboard_shortcuts_delete_recipe()),
                        ]))
                        p .text-center {
                            @let ctrl_markup = html! { kbd class="kbd" { "Ctrl" } };
                            @let cmd_markup = html! { kbd class="kbd" { "Cmd" } };
                            (inject_markup_in_message(&messages.keyboard_shortcuts_macos_replacement("Ctrl", "Cmd"), &[
                                ("Ctrl", ctrl_markup),
                                ("Cmd", cmd_markup),
                            ], &Replace::All))
                        }
                    }
                }
            }
        }
    }
}

fn render_shortcuts_table(title: &Message, shortcuts: &[(&[&str], &Message)]) -> Html {
    html! {
        div {
            p .font-medium {
                (title)
            }
            div class="overflow-x-auto" {
                table class="table table-zebra table-sm" {
                    tbody {
                        @for (keys, description) in shortcuts {
                            tr {
                                td class="w-48" {
                                    @for (idx, key) in keys.iter().enumerate() {
                                        kbd class="kbd" { (key) }
                                        @if idx != keys.len() - 1 {
                                            " + "
                                        }
                                    }
                                }
                                td {
                                    (description)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
