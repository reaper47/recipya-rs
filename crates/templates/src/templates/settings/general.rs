use jiff::tz;
use maud::{Html, html};

use l10n::Messages;
use models::{language::Language, settings::UserSettingDetails};

use crate::settings::theme::themes_palette;

pub fn settings_general(
    user_settings: &UserSettingDetails,
    languages: &[Language],
    messages: &Messages,
) -> Html {
    html! {
        div #settings-general class="p-3 max-h-96 hidden" {
            div class="flex justify-between items-center text-sm" {
                div {
                    p .font-semibold {
                        (messages.settings_general_theme())
                    }
                    p class="font-normal text-xs" {
                        (messages.settings_general_theme_description())
                    }
                }
                (themes_palette(false, &user_settings.default_theme, &user_settings.selected_theme, messages))
            }
            div class="flex justify-between items-center text-sm mt-2" {
                div {
                    p .font-semibold {
                        (messages.settings_general_language())
                    }
                    p class="font-normal text-xs" {
                        (messages.settings_general_language_description())
                    }
                }
                select name="locale" class="block w-fit select select-bordered select-sm" hx-post="/settings/language" {
                    @for lang in languages {
                        option value=(lang.id) selected[lang.locale == user_settings.selected_locale] {
                            (lang.name)
                        }
                    }
                }
            }
            div class="flex justify-between items-center text-sm mt-2" {
                div {
                    p .font-semibold {
                        (messages.settings_general_paper_size())
                    }
                    p class="text-xs" {
                        (messages.settings_general_paper_size_description())
                    }
                    button class="btn btn-xs mt-2"
                        hx-get="/paper-sizes"
                        hx-trigger="mousedown"
                        hx-target="#paper-sizes-dialog"
                        _="on click open #paper-sizes-dialog" {
                        (messages.settings_general_view_sizes())
                    }
                }
                select #settings-general-paper-size name="paper-size" class="block w-fit select select-bordered select-sm" hx-post="/settings/paper-size" hx-swap="none" {
                    @for (category, papers) in &user_settings.paper_sizes {
                        optgroup label=(category) {
                            @for paper in papers {
                                option value=(paper.id) selected[paper.id == user_settings.paper_size_id] {
                                    (paper.name)
                                }
                            }
                        }
                    }
                }
            }
            div class="flex justify-between items-center text-sm mt-2" {
                @let selected_tz = user_settings.tz_name();
                div {
                    p .font-semibold {
                        (messages.settings_general_timezone())
                    }
                    p class="text-xs" {
                        (messages.settings_general_timezone_description())
                    }
                }
                select #settings-general-tz name="tz" class="block w-fit select select-bordered select-sm" hx-post="/settings/tz" hx-swap="none" {
                    @for tz in all_tz() {
                            option value=(tz) selected[tz == selected_tz] { (tz) }
                        }
                }
            }
        }
    }
}

fn all_tz() -> Vec<String> {
    let mut all_tz: Vec<String> = tz::db()
        .available()
        .map(|name| name.as_str().to_owned())
        .filter(|name| !name.to_lowercase().starts_with("etc/"))
        .collect();
    all_tz.sort_unstable();
    all_tz
}
