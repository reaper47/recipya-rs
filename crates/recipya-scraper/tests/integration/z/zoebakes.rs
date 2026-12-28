use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
#[allow(clippy::too_many_lines)]
async fn test_zoebakes_ok() -> Result<()> {
    let got = scrape(Website::ZoeBakes, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            aggregate_rating: vec![AggregateRating {
                r#type: AtType::AggregateRating.to_opt(),
                rating_value: vec![AggregateRatingRatingValueFieldEnum::Text("5".into())],
                rating_count: vec![1],
                ..Default::default()
            }],
            date_published: vec!["2019-02-13T18:51:17+00:00".into()],
            description: vec![
                RecipeDescriptionFieldEnum::Text("Cinnamon rolls are a classic breakfast treat for any special occasion. You'll be surprised how easy this recipe is to make, and the resulting cinnamon rolls are pillowy and delicious, with the perfect amount of cinnamon and sweetness.".into())
            ],
            image: vec![
                RecipeImageFieldEnum::URL(
                    "https://www.zoebakes.com/wp-content/uploads/2019/02/valentine-cinnamon-rolls-ZoeBakes-9-of-8.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://www.zoebakes.com/wp-content/uploads/2019/02/valentine-cinnamon-rolls-ZoeBakes-9-of-8-500x500.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://www.zoebakes.com/wp-content/uploads/2019/02/valentine-cinnamon-rolls-ZoeBakes-9-of-8-500x375.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://www.zoebakes.com/wp-content/uploads/2019/02/valentine-cinnamon-rolls-ZoeBakes-9-of-8-480x270.jpg".into(),
                ),
            ],
            name: vec!["Cinnamon Rolls".into()],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text(
                    "2 1/2 lbs Brioche Dough".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1/2 cup sugar".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1/2 cup brown sugar".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 tbsp cinnamon".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 tsp orange zest".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "6 tbsp butter, melted".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "8 oz cream cheese, room temp".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "6 tbsp confectioners' sugar".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "4 tbsp heavy cream".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 tsp vanilla extract".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1/2 tsp orange zest".into(),
                ),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.zoebakes.com/2019/02/13/valentines-day-cinnamon-rolls/#wprm-recipe-14807-step-0-0".into(),
                        ],
                        name: vec![
                            "Give the dough 3 or 4 turns to help bind the gluten and give the rolls great texture. Rest the dough for 15-20 minutes.".into(),
                        ],
                        text: vec![
                            "Give the dough 3 or 4 turns to help bind the gluten and give the rolls great texture. Rest the dough for 15-20 minutes.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.zoebakes.com/2019/02/13/valentines-day-cinnamon-rolls/#wprm-recipe-14807-step-0-1".into(),
                        ],
                        name: vec![
                            "Once the dough is ready, roll it to 1/4-inch thick rectangle. Brush the entire surface with the melted butter. In a small bowl mix together the sugars, cinnamon and zest.".into(),
                        ],
                        text: vec![
                            "Once the dough is ready, roll it to 1/4-inch thick rectangle. Brush the entire surface with the melted butter. In a small bowl mix together the sugars, cinnamon and zest.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.zoebakes.com/2019/02/13/valentines-day-cinnamon-rolls/#wprm-recipe-14807-step-0-2".into(),
                        ],
                        name: vec![
                            "Spread the mixture over the butter topped dough. Use your hands to make sure you have an even coat of the sugar. Then roll the dough up, starting at the short end.".into(),
                        ],
                        text: vec![
                            "Spread the mixture over the butter topped dough. Use your hands to make sure you have an even coat of the sugar. Then roll the dough up, starting at the short end.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.zoebakes.com/2019/02/13/valentines-day-cinnamon-rolls/#wprm-recipe-14807-step-0-3".into(),
                        ],
                        name: vec![
                            "Use a&nbsp;Bread Knife,&nbsp;Kitchen Scissors&nbsp;or floss to cut the log into 8,10, or 12 equal pieces.".into(),
                        ],
                        text: vec![
                            "Use a&nbsp;Bread Knife,&nbsp;Kitchen Scissors&nbsp;or floss to cut the log into 8,10, or 12 equal pieces.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.zoebakes.com/2019/02/13/valentines-day-cinnamon-rolls/#wprm-recipe-14807-step-0-4".into(),
                        ],
                        name: vec![
                            "Set the buns on a parchment lined&nbsp;Sheet Pan&nbsp;or in a buttered baking dish. Give them about 1 1/2 to 2-inches between them. It is okay if they rise together in the oven.".into(),
                        ],
                        text: vec![
                            "Set the buns on a parchment lined&nbsp;Sheet Pan&nbsp;or in a buttered baking dish. Give them about 1 1/2 to 2-inches between them. It is okay if they rise together in the oven.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.zoebakes.com/2019/02/13/valentines-day-cinnamon-rolls/#wprm-recipe-14807-step-0-5".into(),
                        ],
                        name: vec![
                            "Loosely cover the buns and let them rest between 1 1/2 to 2 hours. The long rest will insure that you have a fluffy bun. (You can set these up the night before&nbsp;and let them rest overnight in the refrigerator. In the morning take them out and let them sit on the counter for about 45 minutes to an hour.)&nbsp;You may get away with slightly shorter rise, but the buns will not be quite as soft.".into(),
                        ],
                        text: vec![
                            "Loosely cover the buns and let them rest between 1 1/2 to 2 hours. The long rest will insure that you have a fluffy bun. (You can set these up the night before&nbsp;and let them rest overnight in the refrigerator. In the morning take them out and let them sit on the counter for about 45 minutes to an hour.)&nbsp;You may get away with slightly shorter rise, but the buns will not be quite as soft.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.zoebakes.com/2019/02/13/valentines-day-cinnamon-rolls/#wprm-recipe-14807-step-0-6".into(),
                        ],
                        name: vec![
                            "Preheat the oven to 350°F and place the rack in the middle of the oven.".into(),
                        ],
                        text: vec![
                            "Preheat the oven to 350°F and place the rack in the middle of the oven.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.zoebakes.com/2019/02/13/valentines-day-cinnamon-rolls/#wprm-recipe-14807-step-0-7".into(),
                        ],
                        name: vec![
                            "Bake for about 25 to 30 minutes, just until the centers are set when poked with your finger (they should be caramel colored). Let them cool for about 10 minutes.".into(),
                        ],
                        text: vec![
                            "Bake for about 25 to 30 minutes, just until the centers are set when poked with your finger (they should be caramel colored). Let them cool for about 10 minutes.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
            ],
            url: vec!["https://www.zoebakes.com/2019/02/13/valentines-day-cinnamon-rolls/".into()],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
