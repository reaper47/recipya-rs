use maud::{Html, html};

use l10n::Messages;
use models::{Recipe, settings::UserSettingDetails};

use crate::templates::{
    common::{SEARCH_INPUT_JS, cancel_submit_form_actions},
    icons,
};

pub(crate) fn supported_nutrition_sources_dialog(
    settings: &UserSettingDetails,
    messages: &Messages,
) -> Html {
    html! {
        dialog #supported-nutrition-sources-dialog class="justify-self-center self-center" {
            div class="card bg-base-100 shadow-sm min-w-[50vw]" {
                div .card-body {
                    h3 .mb-1 {
                        label class="input input-sm" {
                            svg class="h-[1em] opacity-50" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" {
                                g stroke-linejoin="round" stroke-linecap="round" stroke-width="2.5" fill="none" stroke="currentColor" {
                                    circle cx="11" cy="11" r="8" {}
                                    path d="m21 21-4.3-4.3" {}
                                 }
                            }
                            input type="search" placeholder=(messages.nutrition_sources_dialog_search_placeholder()) _=(Html::from_already_escaped_const(SEARCH_INPUT_JS));
                        }
                    }
                    div class="overflow-auto h-96" {
                        table class="table table-zebra table-sm" {
                            thead {
                                tr .text-center {
                                    th .py-1 { (messages.column_number()) }
                                    th .py-1 { (messages.column_name()) }
                                    th .py-1 { (messages.column_description()) }
                                    th .py-1 { (messages.column_country()) }
                                    th .py-1 { (messages.nutrition_sources_dialog_last_updated()) }
                                    th .py-1 { (messages.column_website()) }
                                }
                            }
                            tbody #search-results {
                                @for (idx, source) in settings.nutrition_sources.iter().enumerate() {
                                    tr {
                                        td .py-1 { (idx + 1) }
                                        td .py-1 { (source.name) }
                                        td .py-1 { (source.description) }
                                        td .py-1 { (source.country) }
                                        td .py-1 {
                                            (source.updated_on.map_or_else(
                                                || messages.unknown().to_string(),
                                                |date| date.to_string(),
                                            ))
                                        }
                                        td .py-1 {
                                            a .link href=(source.url) target="_blank" {
                                                (messages.action_visit())
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div class="card-actions justify-end" {
                        button class="btn btn-sm" onclick="this.closest('dialog').close()" {
                            (messages.action_close())
                        }
                    }
                }
            }
        }
    }
}

pub(crate) const fn paper_sizes_dialog() -> Html {
    html! {
        dialog #paper-sizes-dialog class="justify-self-center self-center" {}
    }
}

pub(crate) const fn export_data_dialog() -> Html {
    html! {
        dialog #export-data-dialog class="justify-self-center self-center" {}
    }
}

/// Renders the content of the export data dialog.
pub fn render_export_data_dialog_recipes(
    current_url: &str,
    recipes: Vec<Recipe>,
    messages: &Messages,
) -> Html {
    html! {
        form class="card bg-base-100 shadow-sm min-w-[50vw]"
            hx-post="/settings/export-data"
            hx-indicator="#export-data-spinner"
            hx-on:download-ready="document.querySelector('#export-data-dialog').close(); window.location.href = event.detail.url;" {
            div .card-body {
                h3 class="mb-1 grid grid-flow-col" {
                    label class="input input-sm" {
                        svg class="h-[1em] opacity-50" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" {
                            g stroke-linejoin="round" stroke-linecap="round" stroke-width="2.5" fill="none" stroke="currentColor" {
                                circle cx="11" cy="11" r="8" {}
                                path d="m21 21-4.3-4.3" {}
                             }
                        }
                        input type="search" placeholder=(messages.search_recipe_input_placeholder()) _=(Html::from_already_escaped_const(SEARCH_INPUT_JS));
                    }
                    select required name="type" class="[display:ruby] md:block select select-sm w-fit place-self-end" {
                        option value="json" selected { "JSON" }
                        option value="markdown" { "Markdown" }
                        option value="pdf" { "PDF" }
                        option value="text" { "Text" }
                    }
                }
                div class="overflow-auto h-[50vh]" {
                    table class="table table-zebra table-sm" {
                        thead {
                            tr .text-center {
                                th class="py-1 text-left" {
                                    label {
                                        input type="checkbox" class="checkbox"
                                            _="on change set <input.checkbox-recipe-id/>'s checked to my checked then call checkDataSubmit('checkbox-recipe-id', 'export-data-submit-button')";
                                    }
                                }
                                th .py-1 { (messages.column_name()) }
                                th .py-1 { (messages.export_data_table_favourite()) }
                                th .py-1 { (messages.export_data_table_rating()) }
                                th .py-1 { (messages.export_data_table_page()) }
                                th .py-1 { (messages.column_source()) }
                            }
                        }
                        tbody #search-results {
                            @for recipe in recipes {
                                tr {
                                    td .py-1 {
                                        label {
                                            input type="checkbox" name="recipe-ids" class="checkbox-recipe-id checkbox" value=(recipe.id)
                                                _="on change call checkDataSubmit('checkbox-recipe-id', 'export-data-submit-button')";
                                        }
                                    }
                                    td .py-1 { (recipe.name) }
                                    td class="py-1 text-center select-none" {
                                        @if recipe.is_favourite {
                                            span aria-label=(messages.export_data_table_favourite()) { "♥" }
                                        }
                                    }
                                    td .py-1.text-center {
                                        (recipe.rating)
                                    }
                                    td .py-1.text-center {
                                        a class="link" href={ (current_url) "/recipes/" (recipe.id) } target="_blank" {
                                            (messages.action_view())
                                        }

                                    }
                                    td .py-1.text-center {
                                        a class="link" href=(recipe.source) target="_blank" {
                                            (messages.action_visit())
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                (cancel_submit_form_actions(icons::arrow_down_tray(), "export-data-submit-button", true, messages))
            }
        }
    }
}
