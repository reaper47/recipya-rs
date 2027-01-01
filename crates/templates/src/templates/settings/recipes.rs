use math::cooking::units::system::MeasurementSystem;
use maud::{Html, html};

use l10n::Messages;
use models::{recipe::structs::recipe::Category, settings::UserSettingDetails};
use nutrition::NutritionDataSource;
use strum::IntoEnumIterator;

#[allow(clippy::too_many_lines)]
pub(super) fn settings_recipes(
    categories: &[Category],
    settings: &UserSettingDetails,
    messages: &Messages,
) -> Html {
    html! {
        div #settings-recipes class="p-3 md:h-[50vh] overflow-y-auto" {
            div class="flex justify-between items-center text-sm" {
                details .w-full {
                    summary class="font-semibold cursor-default select-none" {
                        (messages.settings_recipes_categories())
                    }
                    div class="flex flex-wrap gap-2 p-2" {
                        @for category in categories.iter().map(|c| c.name.as_str()) {
                            div class="category-badge badge badge-outline p-3 pr-0" {
                                form class="inline-flex" hx-delete="/recipes/categories" hx-target="closest <div/>" hx-swap="delete" {
                                    input type="hidden" name="category" value=(category);
                                    span class="select-none" { (category) }
                                    button type="submit" class="btn btn-xs btn-circle btn-ghost" {
                                        "X"
                                    }
                                }
                            }
                        }
                    }
                    div class="badge badge-outline p-3 pr-0 ml-2" {
                        form .inline-flex hx-post="/recipes/categories" hx-target="closest <div/>" hx-swap="outerHTML" {
                            label .form-control {
                                input required type="text" placeholder=(messages.settings_recipes_new_category()) class="input input-ghost input-xs w-[16ch] focus:outline-none" name="category" autocomplete="off";
                            }
                            button class="btn btn-xs btn-circle btn-ghost" {
                                (Html::from_already_escaped_const("&#10003;"))
                            }
                        }
                    }
                }
            }
            label class="flex justify-between items-center text-sm mt-3" for="settings-recipes-bold-ingredients" {
                div {
                    span .font-semibold {
                        (messages.settings_recipes_bold_ingredients())
                    }
                    br;
                    span .text-xs {
                        (messages.settings_recipes_bold_ingredients_description())
                    }
                }
                input type="checkbox" name="bold-ingredients" #settings-recipes-bold-ingredients .checkbox
                  checked[settings.is_bold_ingredients]
                  hx-post="/settings/bold-ingredients"
                  hx-trigger="click";
            }
            div class="divider m-0" {}
            div class="flex justify-between items-center text-sm" {
                label for="settings-recipes-measurement-system" .font-semibold {
                    (messages.settings_recipes_measurement_system())
                }
                select #settings-recipes-measurement-system name="system" class="block w-fit select select-bordered select-sm" hx-post="/settings/measurement-system" hx-swap="none" {
                    @for system in MeasurementSystem::iter() {
                        option value=(system) selected[system == settings.measurement_system] {
                            (system)
                        }
                    }
                }
            }
            label class="flex justify-between items-center text-sm mt-2" for="settings-recipes-convert" {
                div {
                    span .font-semibold {
                        (messages.settings_recipes_convert_automatically())
                    }
                    br;
                    span class="text-xs" {
                        (messages.settings_recipes_convert_automatically_description())
                    }
                }
                input type="checkbox" name="convert" #settings-recipes-convert .checkbox
                  checked[settings.is_convert_automatically]
                  hx-post="/settings/convert-automatically"
                  hx-trigger="click";
            }
            div class="divider m-0" {}
            div class="flex justify-between items-center text-sm" {
                div {
                    p .font-semibold {
                        (messages.settings_recipes_nutrition_data_source())
                    }
                    p .text-xs {
                        (messages.settings_recipes_nutrition_data_source_description())
                    }
                    button class="btn btn-xs mt-2" _="on click open #supported-nutrition-sources-dialog" {
                        (messages.settings_recipes_view_sources())
                    }
                }
                select #settings-recipes-nutrition-source name="nutrition-source" class="block w-fit select select-bordered select-sm" hx-post="/settings/nutrition/source" hx-swap="none" {
                    optgroup label=(messages.country_usa()) {
                        option value=(NutritionDataSource::USDAFoodDataCentral) selected[NutritionDataSource::USDAFoodDataCentral == settings.nutrition_source] {
                            (NutritionDataSource::USDAFoodDataCentral)
                        }
                    }
                }
            }
            div class="divider m-0" {}
            div class="flex justify-between items-center text-sm" {
                details .w-full {
                    summary class="font-semibold cursor-default select-none" {
                        (messages.placeholders_title())
                    }
                    div class="flex flex-wrap gap-2 p-2 flex-row" {
                        div .max-w-60 {
                            p class="text-center mb-1 font-medium underline" {
                                (messages.recipes())
                            }
                            form hx-post="/placeholder" hx-encoding="multipart/form-data" hx-swap="none"
                                  _=(Html::from_already_escaped_const("on htmx:afterRequest call reloadImg('/data/images/Placeholders/placeholder.recipe.webp')")) {
                                img src="/data/images/Placeholders/placeholder.recipe.webp" alt="Recipe placeholder" class="w-60 h-60";
                                input type="hidden" name="name" value="recipe";
                                input type="file" name="images" class="file-input file-input-bordered file-input-sm max-w-60 mt-1";
                                button class="btn btn-neutral btn-sm btn-block my-1" {
                                    (messages.action_update())
                                }
                            }
                            button class="btn btn-error btn-sm btn-block"
                                   hx-post="/placeholder/restore"
                                   hx-vals=r#"js:{t: "recipe"}"#
                                   hx-swap="none"
                                   _=(Html::from_already_escaped_const("on htmx:afterRequest call reloadImg('/data/images/Placeholders/placeholder.recipe.webp')")) {
                                (messages.action_restore_original())
                            }
                        }
                        div class="max-w-60" {
                            p class="text-center mb-1 font-medium underline" {
                                (messages.cookbooks())
                            }
                            form hx-post="/placeholder" hx-encoding="multipart/form-data" hx-swap="none"
                                 _=(Html::from_already_escaped_const("on htmx:afterRequest call reloadImg('/data/images/Placeholders/placeholder.cookbook.webp')")) {
                                img src="/data/images/Placeholders/placeholder.cookbook.webp" alt="Cookbook placeholder" class="w-60 h-60";
                                input type="hidden" name="name" value="cookbook";
                                input type="file" name="images" class="file-input file-input-bordered file-input-sm max-w-60 mt-1";
                                button class="btn btn-neutral btn-sm btn-block my-1" {
                                    (messages.action_update())
                                }
                            }
                            button class="btn btn-error btn-sm btn-block"
                                   hx-post="/placeholder/restore"
                                   hx-vals=r#"js:{name: "cookbook"}"#
                                   hx-swap="none"
                                   _=(Html::from_already_escaped_const("on htmx:afterRequest call reloadImg('/data/images/Placeholders/placeholder.cookbook.webp')")) {
                                (messages.action_restore_original())
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Renders a new recipe category form.
pub fn new_recipe_category(category: &str, messages: &Messages) -> Html {
    html! {
        div class="badge badge-outline p-3 pr-0" {
            form .inline-flex hx-delete="/recipes/categories" hx-target=(Html::from_already_escaped_const("closest <div/>")) hx-swap="delete" {
                input type="hidden" name="category" value=(category);
                span .select-none { (category) }
                button type="submit" .btn.btn-xs.btn-ghost { "X" }
            }
        }
        (empty_recipe_category(messages))
    }
}

fn empty_recipe_category(messages: &Messages) -> Html {
    html! {
        div class="badge badge-outline p-3 pr-0" {
            form .inline-flex hx-post="/recipes/categories" hx-target=(Html::from_already_escaped_const("closest <div/>")) hx-swap="outerHTML" {
                label .input {
                    input required type="text" placeholder=(messages.settings_recipes_new_category()) class="input input-ghost input-xs w-[16ch] focus:outline-none" name="category" autocomplete="off";
                }
                button .btn.btn-xs.btn-ghost {
                    (Html::from_already_escaped_const("&#10003;"))
                }
            }
        }
    }
}
