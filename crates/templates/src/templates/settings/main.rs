use maud::{Html, html};

use l10n::Messages;
use models::{
    data::Data, language::Language, recipe::structs::recipe::Category,
    settings::UserSettingDetails, user::User,
};

use crate::{
    settings::{
        SettingsForView,
        about::settings_about,
        account::settings_account,
        admin::settings_admin,
        connections::settings_connections,
        data::settings_data,
        dialogs::{export_data_dialog, paper_sizes_dialog, supported_nutrition_sources_dialog},
        general::settings_general,
        recipes::settings_recipes,
        server::settings_server,
    },
    templates::icons,
};

/// Renders the settings dialog.
pub fn settings(
    data: &Data,
    users: Option<Vec<User>>,
    user_settings: &UserSettingDetails,
    categories: &[Category],
    languages: &[Language],
    config: &SettingsForView,
    messages: &Messages,
) -> Html {
    let onclick = |settings_block_id: &str| -> Html {
        Html::from_already_escaped(format!(
            "on mousedown add .hidden to the children of #settings-blocks then remove .hidden from #settings-{settings_block_id}"
        ))
    };

    html! {
        script type="text/hyperscript" {
            (Html::from_already_escaped_const(r"behavior ReselectTab
                  on 'language-changed' from body
                    call htmx.ajax('GET', window.location.href, {target: '#content', swap: 'innerHTML'})
                    set $refreshed to true
                  end
                  on htmx:afterSettle
                    if $refreshed
                      set $refreshed to false
                      set tabs to <.setting-tab/> in me
                      send mousedown to tabs[1]
                      remove .menu-active from tabs[0]
                      add .menu-active to tabs[1]
                    end
                  end
                end"))
        }

        div class="flex flex-col menu-sm sm:flex-row sm:menu-md" hx-get="/settings" hx-trigger="language-changed from:body" _="install ReselectTab" {
            ul class="menu menu-horizontal flex-nowrap overflow-x-auto w-full sm:overflow-x-clip sm:w-48 sm:menu-vertical"
               _=(Html::from_already_escaped_const("on click remove .menu-active from .setting-tab then add .menu-active to closest <a/> to event.target")) {

                li {
                    a #settings-recipes-tab class="setting-tab menu-active" _=(onclick("recipes")) {
                        (icons::cube_transparent())
                        (messages.recipes())
                    }
                }
                li {
                    a #settings-general-tab class="setting-tab" _=(onclick("general")) {
                        (icons::cpu())
                        (messages.settings_tabs_general())
                    }
                }
                li {
                    a #settings-connections-tab class="setting-tab" _=(onclick("connections")) {
                        (icons::cloud())
                        (messages.settings_tabs_connections())
                    }
                }
                li {
                    a #settings-data-tab class="setting-tab" _=(onclick("data")) {
                        (icons::circle_stack())
                        (messages.settings_tabs_data())
                    }
                }
                @if data.is_admin {
                    li {
                        a #settings-server-tab class="setting-tab" _=(onclick("server")) {
                            (icons::server())
                            (messages.settings_tabs_server())
                        }
                    }
                    li {
                        a #settings-admin-tab class="setting-tab" _=(onclick("admin")) {
                            (icons::building_library())
                            (messages.settings_tabs_admin())
                        }
                    }
                }
                li {
                    a #settings-account-tab class="setting-tab" _=(onclick("account")) {
                        (icons::user_circle())
                        (messages.settings_tabs_account())
                    }
                }
                li {
                    a #settings-about-tab class="setting-tab" _=(onclick("about")) {
                        (icons::information_circle(false))
                        (messages.settings_tabs_about())
                    }
                }
            }
            div #settings-blocks class="w-full md:h-[50vh] md:max-h-[50vh]" style="padding-right: 1rem" {
                (settings_recipes(categories, user_settings, messages))
                (settings_general(user_settings, languages, messages))
                (settings_connections(config, messages, data.is_admin))
                @if data.is_admin {
                    (settings_server(data, config, messages))
                    (settings_admin(&users.unwrap_or_default(), user_settings, config.states.demo, messages))
                }
                (settings_data(data, messages))
                (settings_account(messages))
                (settings_about(data, messages))
            }
        }
        (export_data_dialog())
        (paper_sizes_dialog())
        (supported_nutrition_sources_dialog(user_settings, messages))
    }
}
