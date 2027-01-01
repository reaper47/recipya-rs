use maud::{Html, html};
use strum::IntoEnumIterator;

use l10n::Messages;
use models::theme::Theme;

pub fn themes_palette(
    is_set_default: bool,
    default_theme: &Theme,
    selected_theme: &Theme,
    messages: &Messages,
) -> Html {
    let theme_id = if is_set_default {
        "theme-name-default"
    } else {
        "theme-name"
    };

    let palette_id = if is_set_default {
        "themes-palette-default"
    } else {
        "themes-palette"
    };

    let selected_theme = if selected_theme == &Theme::Default {
        default_theme
    } else {
        selected_theme
    };

    let init = if is_set_default {
        format!(
            "on load put '{default_theme}' into #{theme_id} then call themeChange(document.querySelector('#{palette_id}'))"
        )
    } else {
        format!(
            "on load put '{selected_theme}' into #{theme_id} then call themeChange(document.querySelector('#{palette_id}'))"
        )
    };

    let endpoint = if is_set_default {
        "/settings/theme-default"
    } else {
        "/settings/theme-selected"
    };

    html! {
        div id=(palette_id) class="dropdown dropdown-end hidden z-30 [@supports(color:oklch(0%_0_0))]:block" _=(Html::from_already_escaped(init)) {
            div tabindex="0" role="button" class="btn btn-sm btn-outline w-40 justify-between" {
                svg width="20" height="20" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" class="h-5 w-5 stroke-current" {
                    path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M7 21a4 4 0 01-4-4V5a2 2 0 012-2h4a2 2 0 012 2v12a4 4 0 01-4 4zm0 0h12a2 2 0 002-2v-4a2 2 0 00-2-2h-2.343M11 7.343l1.657-1.657a2 2 0 012.828 0l2.829 2.829a2 2 0 010 2.828l-8.486 8.485M7 17h.01" {}
                }
                span id=(theme_id) class="font-normal md:inline" {
                    (messages.settings_general_theme())
                }
                svg width="12px" height="12px" class="h-2 w-2 fill-current opacity-60 sm:inline-block" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2048 2048" {
                    path d="M1799 349l242 241-1017 1017L7 590l242-241 775 775 775-775z" {}
                }
            }
            div tabindex="0" class="dropdown-content bg-base-200 text-base-content rounded-box top-px h-[28.6rem] max-h-[calc(100vh-10rem)] w-56 overflow-y-auto shadow-2xl mt-12" {
                div class="grid grid-cols-1 gap-3 p-3" {
                    @if is_set_default {
                        @for theme in Theme::iter().skip(1) {
                            (render_theme(&theme, endpoint, theme_id))
                        }
                    } @else {
                        @for theme in Theme::iter() {
                            (render_theme(&theme, endpoint, theme_id))
                        }
                    }
                    a class="outline-base-content overflow-hidden rounded-lg text-center" href="/theme-generator/" {
                        p class="px-2 text-xs" {
                            (messages.settings_general_themes_credits())
                        }
                    }
                }
            }
        }
    }
}

fn render_theme(theme_name: &Theme, endpoint: &str, theme_id: &str) -> Html {
    if endpoint == "/settings/theme-default" {
        html! {
            button class="outline-base-content text-start outline-offset-4"
                    hx-post=(endpoint)
                    hx-vals=(format!(r#"{{"theme": "{theme_name}"}}"#))
                    hx-headers=(r#"{"Content-Type": "application/json"}"#)
                    hx-trigger="click"
                    hx-swap="none"
                    hx-on::after-request="this.closest('.dropdown').querySelector(':focus')?.blur()"
                    _=(Html::from_already_escaped(format!("on click put '{theme_name}' into #{theme_id}"))) {
                (render_theme_button_content(theme_name))
            }
        }
    } else {
        html! {
            button class="outline-base-content text-start outline-offset-4"
                    data-act-class="[&_svg]:visible"
                    data-set-theme=(theme_name)
                    hx-post=(endpoint)
                    hx-vals=(format!(r#"{{"theme": "{theme_name}"}}"#))
                    hx-headers=(r#"{"Content-Type": "application/json"}"#)
                    hx-trigger="click"
                    hx-swap="none"
                    _=(Html::from_already_escaped(format!("on click put '{theme_name}' into #{theme_id}"))) {
                (render_theme_button_content(theme_name))
            }
        }
    }
}

fn render_theme_button_content(theme_name: &Theme) -> Html {
    html! {
        span class="bg-base-100 rounded-btn text-base-content block w-full cursor-pointer font-sans" {
            span class="grid grid-cols-5 grid-rows-3" {
                span class="col-span-5 row-span-3 row-start-1 flex items-center gap-2 px-4 py-3" {
                    svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="currentColor" class="invisible h-3 w-3 shrink-0" {
                        path d="M20.285 2l-11.285 11.567-5.286-5.011-3.714 3.716 9 8.728 15-15.285z" {}
                    }
                    span class="flex-grow text-sm font-medium" { (theme_name) }
                    span class="flex h-full shrink-0 flex-wrap gap-1" data-theme=(theme_name) {
                        span class="bg-primary rounded-badge w-2" {}
                        span class="bg-secondary rounded-badge w-2" {}
                        span class="bg-accent rounded-badge w-2" {}
                        span class="bg-neutral rounded-badge w-2" {}
                    }
                }
            }
        }
    }
}
