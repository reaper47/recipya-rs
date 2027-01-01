use maud::{Html, html};

use l10n::Messages;
use models::data::Data;

use crate::templates::icons;

pub fn settings_data(_data: &Data, messages: &Messages) -> Html {
    html! {
       div #settings-data class="hidden p-3" {
            div class="flex justify-between items-center text-sm" {
                div {
                    p .font-semibold {
                        (messages.export_data_form())
                    }
                    p class="text-xs" {
                        (messages.export_data_form_description())
                    }
                }
                button class="btn btn-soft btn-sm"
                    hx-get="/settings/export-data"
                    hx-on::after-request="if (event.detail.successful) document.querySelector('#export-data-dialog').showModal()"
                    hx-target="#export-data-dialog"
                    hx-swap="innerHTML" {
                    (icons::chevron_right())
                }
            }
            /*@if data.Settings.Backups.len() > 0 {
                div class="divider m-0" {}
                div class="flex justify-between items-center text-sm" {
                    div {
                        p .font-semibold {
                            "Restore from backup"
                        }
                        p class="text-xs block max-w-[45ch]" {
                            "This restores your user data from an automatic backup."
                        }
                    }
                    form class="grid gap-1 grid-flow-col w-fit"
                        hx-post="/settings/backups/restore"
                        hx-include="select[name='date']"
                        hx-swap="none"
                        hx-indicator="#fullscreen-loader"
                        hx-confirm="Continue with this backup? Today's data will be backed up if not already done." {
                        label {
                            select required #file-type name="date" class="select select-bordered select-sm" {
                                @for b in data.Settings.Backups {
                                    option value=(b.Value) selected {
                                        (b.Display)
                                    }
                                }
                            }
                        }
                        button class="btn btn-sm btn-outline" {
                            (icons::rocket_launch())
                        }
                    }
                }
            }*/
        }
    }
}
