use fluent_static::Message;
use maud::{Html, html};

use l10n::Messages;
use models::data::Data;

use crate::settings::SettingsForView;

pub fn settings_server(data: &Data, config: &SettingsForView, messages: &Messages) -> Html {
    html! {
        div #settings-server class="hidden p-3 md:max-h-96" {
            div class="flex justify-between items-center text-sm" {
                div .pt-2 {
                    p class="font-semibold pb-2" {
                        (messages.server_configuration_table_title())
                    }
                    div class="overflow-x-auto" {
                        table class="table table-xs" {
                            thead {
                                tr {
                                    th {}
                                    th { (messages.column_setting()) }
                                    th { (messages.column_description()) }
                                    th { (messages.column_environment()) }
                                    th { (messages.column_value()) }
                                }
                            }
                            tbody {
                                @let options: [(Message, Message, &str, bool); 3] = [
                                    (
                                        messages.server_configuration_table_autologin(),
                                        messages.server_configuration_table_autologin_description(),
                                        "RECIPYA_AUTOLOGIN",
                                        data.states.autologin.into(),
                                    ),
                                    (
                                        messages.server_configuration_table_allow_signups(),
                                        messages.server_configuration_table_allow_signups_description(),
                                        "RECIPYA_ALLOW_SIGNUPS",
                                        data.states.signups.into(),
                                    ),
                                    (
                                        messages.server_configuration_table_is_demo(),
                                        messages.server_configuration_table_is_demo_description(),
                                        "RECIPYA_IS_DEMO",
                                        config.states.demo.into(),
                                    ),
                                ];

                                @for (setting, description, env, value) in options {
                                    tr {
                                        th { }
                                        td { (setting) }
                                        td { (description) }
                                        td { (env) }
                                        td { (value) }
                                    }
                                }
                            }
                        }
                    }
                    p class="pt-2 text-xs text-center" {
                        (messages.settings_general_no_edit_runtime())
                    }
                }
            }
        }
    }
}
