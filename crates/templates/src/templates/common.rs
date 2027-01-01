use l10n::Messages;
use maud::{Html, ToHtml, html};

/// A Hyperscript snippet for filtering table rows.
pub(super) const SEARCH_INPUT_JS: &str = "on input show <tbody>tr/> in next <table/> when its textContent.toLowerCase() contains my value.toLowerCase()";

/// Renders the markup to cancel a form.
pub fn cancel_submit_form_actions(
    submit_content: impl ToHtml,
    button_id: &str,
    is_submit_disabled: bool,
    messages: &Messages,
) -> Html {
    html! {
        div class="card-actions justify-end" {
            button type="button" class="btn btn-sm" onclick="const el = this.closest('dialog, [popover]'); el.matches('dialog') ? el.close() : el.hidePopover()" {
                (messages.action_cancel())
            }
            div .cursor-not-allowed {
                button id=(button_id) type="submit" class="btn btn-sm" disabled=[is_submit_disabled.then_some("")] {
                    img id={ (button_id) "-spinner" } .htmx-indicator src="/public/img/bars.svg" alt=(messages.action_loading());
                    (submit_content)
                }
            }
        }
    }
}
