use diesel::dsl::not;
use diesel::prelude::*;
use diesel_async::{AsyncConnection, RunQueryDsl};
use itertools::Itertools;
use uuid::Uuid;

use repository::{ModelManager, schema};
use support::types::nonempty::NonEmptyVec;

use crate::Recipe;
use crate::recipe::helpers::{
    get_cuisine_id, insert_additional_images, insert_ingredients, insert_instructions,
    insert_keywords, insert_nutrition, insert_sections, insert_tools, insert_videos,
    update_category,
};
use crate::recipe::structs::nutrition::NutritionDetails;
use crate::recipe::structs::recipe::RecipeForCreate;
use crate::recipe::structs::time::TimesForInsert;
use crate::settings::UserSettingDetails;
use crate::{Error, Result};

impl Recipe {
    /// Updates a recipe from the updated fields.
    #[allow(clippy::too_many_lines)]
    pub async fn update(
        mm: &ModelManager,
        user_id: Uuid,
        recipe_id: i64,
        new_recipe: &mut RecipeForCreate,
    ) -> Result<()> {
        let mut old_recipe = Self::get(mm, user_id, recipe_id).await?;

        let (main_image, additional_images) = new_recipe.first_and_rest_images();

        let mut recipe = old_recipe.recipe;
        if recipe.name != new_recipe.name {
            recipe.name.clone_from(&new_recipe.name);
        }
        if recipe.description != new_recipe.description {
            recipe.description.clone_from(&new_recipe.description);
        }
        if recipe.image != main_image {
            recipe.image = main_image;
        }
        if recipe.notes != new_recipe.notes {
            recipe.notes.clone_from(&new_recipe.notes);
        }
        if new_recipe.r#yield != recipe.r#yield {
            recipe.r#yield = new_recipe.r#yield;
        }
        if recipe.source != new_recipe.source {
            recipe.source.clone_from(&new_recipe.source);
        }
        if recipe.rating != new_recipe.rating {
            recipe.rating = new_recipe.rating;
        }

        let user_settings = UserSettingDetails::get(mm, user_id).await?;

        mm.pool
            .get()
            .await?
            .transaction::<_, Error, _>(async |conn| {
                diesel::update(schema::recipes::table.filter(schema::recipes::id.eq(recipe_id)))
                    .set(recipe)
                    .execute(conn)
                    .await?;

                // Additional images
                diesel::delete(
                    schema::additional_images_recipe::table
                        .filter(schema::additional_images_recipe::recipe_id.eq(recipe_id)),
                )
                .execute(conn)
                .await?;

                insert_additional_images(conn, recipe_id, additional_images).await?;

                // Category
                match &new_recipe.category {
                    None if old_recipe.category != *"uncategorized" => {
                        update_category(
                            conn,
                            user_id,
                            &[recipe_id],
                            new_recipe.category.as_deref(),
                        )
                        .await?;
                    }
                    Some(category) if old_recipe.category != *category => {
                        update_category(
                            conn,
                            user_id,
                            &[recipe_id],
                            new_recipe.category.as_deref(),
                        )
                        .await?;
                    }
                    _ => {}
                }

                // Cuisine
                match &new_recipe.cuisine {
                    Some(cuisine) if old_recipe.cuisine != new_recipe.cuisine => {
                        let cuisine_id = get_cuisine_id(conn, cuisine.into()).await?;

                        diesel::delete(
                            schema::cuisines_recipes::table
                                .filter(schema::cuisines_recipes::recipe_id.eq(recipe_id)),
                        )
                        .execute(conn)
                        .await?;

                        diesel::insert_into(schema::cuisines_recipes::table)
                            .values((
                                schema::cuisines_recipes::recipe_id.eq(recipe_id),
                                schema::cuisines_recipes::cuisine_id.eq(cuisine_id),
                            ))
                            .execute(conn)
                            .await?;
                    }
                    None => {
                        diesel::delete(
                            schema::cuisines_recipes::table
                                .filter(schema::cuisines_recipes::recipe_id.eq(recipe_id)),
                        )
                        .execute(conn)
                        .await?;
                    }
                    _ => {}
                }

                // Sections
                let sections_map = insert_sections(conn, new_recipe).await?;

                // Ingredients
                let old_ingredients = &old_recipe.ingredients;
                let new_ingredients = &new_recipe.ingredients;
                let is_ingredients_changed = old_ingredients != new_ingredients;
                if is_ingredients_changed {
                    diesel::delete(
                        schema::ingredients_recipes::table
                            .filter(schema::ingredients_recipes::recipe_id.eq(recipe_id)),
                    )
                    .execute(conn)
                    .await?;

                    insert_ingredients(conn, &sections_map, &new_recipe.ingredients, recipe_id)
                        .await?;
                }

                // Instructions
                let old_instructions = &old_recipe.instructions;
                let new_instructions = &new_recipe.instructions;
                if old_instructions != new_instructions {
                    diesel::delete(
                        schema::instructions_recipes::table
                            .filter(schema::instructions_recipes::recipe_id.eq(recipe_id)),
                    )
                    .execute(conn)
                    .await?;

                    let new_ingredients = new_recipe
                        .ingredients
                        .iter()
                        .cloned()
                        .map(|ing| ing.text)
                        .collect_vec();

                    insert_instructions(
                        conn,
                        &sections_map,
                        &new_recipe.instructions,
                        recipe_id,
                        &new_ingredients,
                    )
                    .await?;
                }

                // Keywords
                old_recipe.keywords.sort();
                new_recipe.keywords.sort();
                new_recipe.keywords.dedup();

                if old_recipe.keywords != new_recipe.keywords {
                    diesel::delete(
                        schema::keywords_recipes::table
                            .filter(schema::keywords_recipes::recipe_id.eq(recipe_id)),
                    )
                    .execute(conn)
                    .await?;

                    insert_keywords(conn, &new_recipe.keywords, user_id, recipe_id).await?;
                }

                // Nutrition
                let all_new_ingredients = new_ingredients.items_as_text();
                let new_ingredients_slice = &all_new_ingredients.as_slice();

                if is_ingredients_changed {
                    insert_nutrition(
                        conn,
                        recipe_id,
                        &new_recipe.nutrition,
                        new_ingredients_slice,
                        &user_settings.nutrition_source,
                        new_recipe.r#yield,
                    )
                    .await?;
                } else if old_recipe.nutrition.is_precalculated() {
                    let new_recipe_nutrition = NutritionDetails::from(&new_recipe.nutrition);

                    if new_recipe_nutrition != old_recipe.nutrition {
                        insert_nutrition(
                            conn,
                            recipe_id,
                            &new_recipe.nutrition,
                            all_new_ingredients.as_slice(),
                            &user_settings.nutrition_source,
                            new_recipe.r#yield,
                        )
                        .await?;
                    }
                }

                // Times
                let times = new_recipe.times.clone().unwrap_or_default();

                let old_times_for_insert = TimesForInsert {
                    recipe_id,
                    prep_seconds: old_recipe.times.prep_seconds,
                    cook_seconds: old_recipe.times.cook_seconds,
                };
                let new_times_for_insert = TimesForInsert {
                    recipe_id,
                    prep_seconds: times.prep_seconds,
                    cook_seconds: times.cook_seconds,
                };
                if old_times_for_insert != new_times_for_insert {
                    diesel::update(
                        schema::times::table.filter(schema::times::recipe_id.eq(recipe_id)),
                    )
                    .set(&new_times_for_insert)
                    .execute(conn)
                    .await?;
                }

                // Tools
                diesel::delete(
                    schema::tools_recipes::table
                        .filter(schema::tools_recipes::recipe_id.eq(recipe_id)),
                )
                .execute(conn)
                .await?;

                insert_tools(conn, &new_recipe.tools, recipe_id).await?;

                // Videos
                diesel::delete(
                    schema::videos_recipes::table
                        .filter(schema::videos_recipes::recipe_id.eq(recipe_id)),
                )
                .execute(conn)
                .await?;

                insert_videos(conn, &new_recipe.videos, recipe_id).await?;

                Ok(())
            })
            .await?;

        Ok(())
    }

    /// Toggles whether the recipe is a favourite.
    pub async fn toggle_favourite(
        mm: &ModelManager,
        user_id: Uuid,
        recipe_id: i64,
    ) -> Result<bool> {
        use schema::recipes;

        let new_value = diesel::update(
            recipes::table
                .filter(recipes::id.eq(recipe_id))
                .filter(recipes::user_id.eq(user_id)),
        )
        .set(recipes::is_favourite.eq(not(recipes::is_favourite)))
        .returning(recipes::is_favourite)
        .get_result::<bool>(&mut mm.pool.get().await?)
        .await?;

        Ok(new_value)
    }

    /// Sets the category for all specified recipes.
    pub async fn update_category(
        mm: &ModelManager,
        category: &str,
        recipe_ids: &NonEmptyVec<i64>,
        user_id: Uuid,
    ) -> Result<()> {
        update_category(
            &mut mm.pool.get().await?,
            user_id,
            recipe_ids.as_ref(),
            (!category.is_empty()).then_some(category),
        )
        .await
    }
}
