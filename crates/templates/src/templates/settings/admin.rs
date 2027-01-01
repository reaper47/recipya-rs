use maud::{Html, html};

use config::DemoState;
use l10n::Messages;
use models::{settings::UserSettingDetails, user::User};

use crate::{settings::theme::themes_palette, templates::icons};

pub(crate) fn settings_admin(
    users: &[User],
    user_settings: &UserSettingDetails,
    demo: DemoState,
    messages: &Messages,
) -> Html {
    html! {
        div #settings-admin class="hidden p-3 md:max-h-96"  {
            div class="flex justify-between items-center text-sm" {
                div {
                    p .font-semibold {
                        (messages.settings_admin_default_theme())
                    }
                    p class="font-normal text-xs" {
                        (messages.settings_admin_default_theme_description())
                    }
                }
                (themes_palette(true, &user_settings.default_theme, &user_settings.selected_theme, messages))
            }
            div class="divider m-0" {}
            @if demo == DemoState::Off {
                div class="flex justify-between items-center text-sm pb-4" {
                    details .w-full {
                        summary class="font-semibold cursor-default select-none" {
                            (messages.users_label())
                        }
                        div class="overflow-x-auto overflow-y-auto max-h-96" {
                            (render_users_table(users, false, messages))
                        }
                    }
                }
            }
        }
    }
}

/// Renders the table to manage users.
pub fn render_users_table(users: &[User], is_swap_oob: bool, messages: &Messages) -> Html {
    if is_swap_oob {
        html! {
            table #users-table class="table table-zebra table-sm" hx-swap-oob="true" {
                tbody {
                    @for (idx, user) in users.iter().enumerate() {
                        (render_user_row(idx + 1, user, messages))
                    }
                    (new_user_row(users.len() + 1, messages))
                }
            }
        }
    } else {
        html! {
            table #users-table class="table table-zebra table-sm" {
                tbody {
                    @for (idx, user) in users.iter().enumerate() {
                        (render_user_row(idx + 1, user, messages))
                    }
                    (new_user_row(users.len() + 1, messages))
                }
            }
        }
    }
}

fn new_user_row(num_users: usize, messages: &Messages) -> Html {
    html! {
        tr id="new-row-user" {
            th { (num_users) }
            td {
                input #email type="email" required
                       placeholder=(messages.email_input_label())
                       class="input input-sm" name="email" autocomplete="off"
                       hx-post="/admin/user"
                       hx-target="#new-row-user"
                       hx-swap="outerHTML"
                       hx-include="#email,#password,#confirm-password"
                       hx-trigger="keydown[key=='Enter']"
                       _="on htmx:afterRequest call document.activeElement.blur()";
            }
            td {
                input #password type="password" required
                       placeholder=(messages.password_input_placeholder())
                       class="input input-sm mb-1" name="password" autocomplete="off"
                       hx-post="/admin/user"
                       hx-target="#new-row-user"
                       hx-swap="outerHTML"
                       hx-include="#email,#password,#confirm-password"
                       hx-trigger="keydown[key=='Enter']"
                       _="on htmx:afterRequest call document.activeElement.blur()";
                input #confirm-password type="password" required
                       placeholder=(messages.confirm_password_input_placeholder())
                       class="input input-sm" name="password-confirm" autocomplete="off"
                       hx-post="/admin/user"
                       hx-target="#new-row-user"
                       hx-swap="outerHTML"
                       hx-include="#email,#password,#confirm-password"
                       hx-trigger="keydown[key=='Enter']"
                       _="on htmx:afterRequest call document.activeElement.blur()";
            }
            td {
                button class="btn btn-ghost btn-square btn-xs"
                  hx-post="/admin/user"
                  hx-target="#new-row-user"
                  hx-swap="outerHTML"
                  hx-include="#email,#password,#confirm-password" {
                    (icons::plus_circle())
                }
            }
        }
    }
}

pub fn new_user_with_new_row(curr_idx: usize, user: &User, messages: &Messages) -> Html {
    html! {
        (render_user_row(curr_idx, user, messages))
        (new_user_row(curr_idx + 1, messages))
    }
}

/// Renders a user row in the user management table.
pub fn render_user_row(idx: usize, user: &User, messages: &Messages) -> Html {
    let user_id = user.id;

    html! {
        tr id={ "user-row-" (idx) } {
            th { (idx) }
            td { (user.email) }
            td { "" }
            td class="grid grid-flow-col gap-2" {
            button type="button" class="btn btn-ghost btn-square btn-xs" hx-get={ "/admin/user/" (user_id) } hx-target={ "#user-row-" (idx) } hx-swap="outerHTML" hx-vals=(format!(r#"{{"row-index": "{idx}"}}"#)) {
                    (icons::pencil(true))
                }
                button type="submit" class="btn btn-ghost btn-square btn-xs" hx-delete={ "/admin/user/" (user_id) } hx-confirm=(messages.users_delete_question()) {
                    (icons::trash())
                }
            }
        }
    }
}

/// Renders the controls to edit the credentials of a user.
pub fn render_edit_user_row(curr_idx: usize, user: &User, messages: &Messages) -> Html {
    let user_id = user.id;
    let hx_target = format!("#user-row-{curr_idx}");

    html! {
        tr id={ "user-row-" (curr_idx) } {
            th { (curr_idx + 1) }
            td { (user.email) }
            td {
                input type="hidden" name="row-index" value=(curr_idx);
                input #password type="password" required
                       placeholder=(messages.new_password_input_label())
                       class="input input-sm mb-1" name="new-password" autocomplete="off"
                       hx-post="/admin/user"
                       hx-target="#new-row-user"
                       hx-swap="outerHTML"
                       hx-include="#email,#password,#confirm-password"
                       hx-trigger="keydown[key=='Enter']"
                       _="on htmx:afterRequest call document.activeElement.blur()";
                input #confirm-password type="password" required
                       placeholder=(messages.confirm_password_input_placeholder())
                       class="input input-sm" name="new-password-confirm" autocomplete="off"
                       hx-post="/admin/user"
                       hx-target="#new-row-user"
                       hx-swap="outerHTML"
                       hx-include="#email,#password,#confirm-password"
                       hx-trigger="keydown[key=='Enter']"
                       _="on htmx:afterRequest call document.activeElement.blur()";
            }
            td class="grid grid-flow-col gap-2" {
                button type="button"
                       class="btn btn-ghost btn-square btn-xs hover:text-green-600"
                       hx-patch=(format!("/admin/user/{user_id}"))
                       hx-target=(hx_target)
                       hx-swap="outerHTML"
                       hx-include="closest tr" {
                    (icons::check_circle())
                }

                button type="button"
                       class="btn btn-ghost btn-square btn-xs hover:text-red-600"
                       hx-get={ "/admin/user/" (user_id) "/row" }
                       hx-target=(hx_target)
                       hx-swap="outerHTML"
                       hx-vals=(format!(r#"{{"row-index": "{curr_idx}"}}"#)) {
                    (icons::x_circle())
                }
            }
        }
    }
}
