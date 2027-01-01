use maud::{Html, html};

use l10n::Messages;

pub fn settings_account(messages: &Messages) -> Html {
    html! {
        div #settings-account class="hidden p-3 md:max-h-96" {
            div class="flex justify-between items-center text-sm" {
                details .w-full {
                    summary class="font-semibold cursor-default select-none" {
                        (messages.change_password_form_title())
                    }
                    form class="flex flex-col text-sm" hx-post="/auth/change-password" hx-indicator="#fullscreen-loader" hx-swap="none" {
                        fieldset class="fieldset" {
                            legend class="fieldset-legend" {
                                (messages.current_password_input_label())
                            }
                            input type="password" placeholder=(messages.current_password_input_placeholder())  class="input input-sm" name="password-current" required;
                        }
                        fieldset class="fieldset" {
                            legend class="fieldset-legend" {
                                (messages.new_password_input_label())
                            }
                            input type="password" placeholder=(messages.new_password_input_placeholder()) class="input input-sm" name="password-new" required;
                        }
                        fieldset class="fieldset" {
                            legend class="fieldset-legend" {
                                (messages.confirm_password_input_label())
                            }
                            input type="password" placeholder=(messages.confirm_password_input_placeholder()) class="input input-sm" name="password-confirm" required;
                        }
                        button class="btn btn-soft btn-sm mt-2" {
                            (messages.action_update())
                        }
                    }
                }
            }
            div class="divider m-0" {}
            div {
                div class="flex justify-between items-center text-sm" {
                    div {
                        p .font-semibold {
                            (messages.delete_account_form_title())
                        }
                        p class="font-normal text-xs" {
                            (messages.delete_account_form_description())
                        }
                    }
                    button type="submit" class="btn btn-soft btn-sm" hx-delete="/auth/user" hx-confirm=(messages.delete_account_form_confirm()) {
                        (messages.action_delete())
                    }
                }
            }
        }
    }
}
