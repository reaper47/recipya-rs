use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
#[allow(clippy::too_many_lines)]
async fn test_almanac_ok() -> Result<()> {
    let got = scrape(Website::Almanac, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            author: vec![RecipeAuthorFieldEnum::Organization(Organization {
                r#type: AtType::Person.to_opt(),
                name: vec!["Ken Haedrich".to_string()],
                url: vec!["https://www.almanac.com/user/585856".into()],
                ..Default::default()
            })],
            date_published: vec![
                "2026-01-26T15:30:58-0500".into(),
            ],
            description: vec![
                RecipeDescriptionFieldEnum::Text(
                    "These Ginger Bran Muffins by Ken Haedrich are hearty, warmly spiced, and just sweet enough to feel like a treat. Moist, tender, and deeply flavorful, they’re ideal for breakfast, snacking, or a cozy afternoon with&nbsp;tea.Made with wheat bran, applesauce, molasses, and both ground and crystallized ginger, they strike a perfect balance between wholesome and&nbsp;indulgent.&nbsp;".into(),
                ),
            ],
            image: vec![
                RecipeImageFieldEnum::ImageObject(ImageObject {
                    r#type: AtType::ImageObject.to_opt(),
                    representative_of_page: vec!["True".into()],
                    height: vec![ImageObjectHeightFieldEnum::Integer(800)],
                    width: vec![ImageObjectWidthFieldEnum::Integer(1200)],
                    url: vec!["https://www.almanac.com/sites/default/files/styles/large/public/recipe-ginger_bran_muffins.jpg?itok=vmioHlih".into()],
                    ..Default::default()
                }.into()),
            ],
            keywords: vec![
                RecipeKeywordsFieldEnum::TextOrURL(
                    "Bread".into(),
                ),
            ],
            name: vec![
                "Ginger Bran Muffins".into(),
            ],
            recipe_category: vec![
                "Bread".into(),
            ],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text(
                    "1-1⁄2 cups all-purpose flour".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "3⁄4 cup plain oat bran or wheat bran (not packaged bran cereal)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "2-1⁄2 teaspoons baking powder".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "3⁄4 teaspoon salt".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1⁄2 teaspoon ground ginger".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1⁄3 cup chopped crystallized ginger".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 large egg".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 cup sweetened or unsweetened applesauce".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1⁄2 cup packed light-brown sugar".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1⁄3 cup vegetable oil".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1⁄4 cup milk".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "2 tablespoons molasses".into(),
                ),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        position: vec![HowToStepPositionFieldEnum::Integer(1)],
                        text: vec![
                            "Preheat the oven to 375°F.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        position: vec![HowToStepPositionFieldEnum::Integer(2)],
                        text: vec![
                            "Butter 10 muffin cups (or 12, for slightly smaller muffins) or line with paper liners.Combine the flour, bran, baking powder, salt, and ground ginger in a large bowl and whisk to blend.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        position: vec![HowToStepPositionFieldEnum::Integer(3)],
                        text: vec![
                            "Add the crystallized ginger, mix, and make a well.In a separate bowl, whisk the egg until frothy.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        position: vec![HowToStepPositionFieldEnum::Integer(4)],
                        text: vec![
                            "Add the applesauce, brown sugar, oil, milk, and molasses and whisk to blend.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        position: vec![HowToStepPositionFieldEnum::Integer(5)],
                        text: vec![
                            "Pour into the well and stir with a wooden spoon until evenly blended.Divide the batter evenly among the prepared cups.Bake for 23 to 25 minutes, or until the muffins form domes that spring back when touched.Transfer the pan to a cooling rack for 5 minutes, then remove the muffins from the pan and place on the rack until ready to serve.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
            ],
            recipe_yield: vec![
                RecipeRecipeYieldFieldEnum::Text(
                    "Makes 10 to 12 muffins.".into(),
                ),
            ],
            url: vec!["https://www.almanac.com/recipe/ginger-bran-muffins".into()],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
