use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
#[allow(clippy::too_many_lines)]
async fn test_zestfulkitchen_ok() -> Result<()> {
    let got = scrape(Website::ZestfulKitchen, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            aggregate_rating: vec![AggregateRating {
                r#type: AtType::AggregateRating.to_opt(),
                rating_value: vec![AggregateRatingRatingValueFieldEnum::Text("5".into())],
                rating_count: vec![6],
                review_count: vec![2],
                ..Default::default()
            }],
            cook_time: vec![DurationOrText::Text("PT5M".into())],
            date_published: vec!["2022-09-08T11:00:00+00:00".into()],
            description: vec![
                RecipeDescriptionFieldEnum::Text("A foolproof smash burger recipe! Quick, easy and loaded with flavor—this is the only burger recipe you'll need.".into()),
            ],
            image: vec![
                RecipeImageFieldEnum::URL("https://zestfulkitchen.com/wp-content/uploads/2022/08/Smash-Burgers_-2.jpg".into()),
                RecipeImageFieldEnum::URL("https://zestfulkitchen.com/wp-content/uploads/2022/08/Smash-Burgers_-2-500x500.jpg".into()),
                RecipeImageFieldEnum::URL("https://zestfulkitchen.com/wp-content/uploads/2022/08/Smash-Burgers_-2-500x375.jpg".into()),
                RecipeImageFieldEnum::URL("https://zestfulkitchen.com/wp-content/uploads/2022/08/Smash-Burgers_-2-480x270.jpg".into()),
            ],
            keywords: vec![
                RecipeKeywordsFieldEnum::TextOrURL("smash burger recipe".into()),
            ],
            name: vec!["Smash Burgers with Mustard Smash Sauce".into()],
            nutrition: vec![
                NutritionInformation {
                    calories: vec![Energy::new("565 kcal")],
                    carbohydrate_content: vec![Mass::new("32 g")],
                    cholesterol_content: vec![Mass::new("119 mg")],
                    context: None,
                    fat_content: vec![Mass::new("30 g")],
                    fiber_content: vec![Mass::new("3 g")],
                    protein_content: vec![Mass::new("40 g")],
                    saturated_fat_content: vec![Mass::new("10 g")],
                    serving_size: vec!["1 burger".into()],
                    sodium_content: vec![Mass::new("1625 mg")],
                    sugar_content: vec![Mass::new("7 g")],
                    r#type: AtType::NutritionInformation.to_opt(),
                    ..Default::default()
                },
            ],
            prep_time: vec![DurationOrText::Text("PT10M".into())],
            recipe_category: vec!["Dinner".into()],
            recipe_cuisine: vec!["American".into()],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text("¼ cup whole-grain mustard".into()),
                RecipeRecipeIngredientFieldEnum::Text("¼ cup prepared yellow mustard".into()),
                RecipeRecipeIngredientFieldEnum::Text("¼ cup olive oil mayonnaise".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 pound (80/20) ground beef".into()),
                RecipeRecipeIngredientFieldEnum::Text("Morton kosher salt".into()),
                RecipeRecipeIngredientFieldEnum::Text("4 brioche buns, (split)".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 medium yellow onion, (very thinly sliced)".into()),
                RecipeRecipeIngredientFieldEnum::Text("½ head iceberg lettuce, (leaves separated)".into()),
                RecipeRecipeIngredientFieldEnum::Text("3 large kosher dill pickles, (thinly sliced + more for serving)".into()),
                RecipeRecipeIngredientFieldEnum::Text("4 slices American cheese, (such as Kraft Singles)".into()),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestfulkitchen.com/smash-burger-recipe/#wprm-recipe-24914-step-0-0".into(),
                        ],
                        name: vec![
                            "For burger sauce, mix together mustards and mayonnaise; set aside.".into(),
                        ],
                        text: vec![
                            "For burger sauce, mix together mustards and mayonnaise; set aside.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestfulkitchen.com/smash-burger-recipe/#wprm-recipe-24914-step-0-1".into(),
                        ],
                        name: vec![
                            "Divide meat into quarters (about 4 ounces each) and roll into balls. Transfer to a plate or small baking sheet.".into(),
                        ],
                        text: vec![
                            "Divide meat into quarters (about 4 ounces each) and roll into balls. Transfer to a plate or small baking sheet.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestfulkitchen.com/smash-burger-recipe/#wprm-recipe-24914-step-0-2".into(),
                        ],
                        name: vec![
                            "Heat a large (12-inch) cast-iron, stainless steel, or carbon steel skillet over medium-high heat until ripping hot and smoking, about 5 minutes.".into(),
                        ],
                        text: vec![
                            "Heat a large (12-inch) cast-iron, stainless steel, or carbon steel skillet over medium-high heat until ripping hot and smoking, about 5 minutes.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestfulkitchen.com/smash-burger-recipe/#wprm-recipe-24914-step-0-3".into(),
                        ],
                        name: vec![
                            "Toast half of the buns, cut side down, in skillet until lightly golden, about 1 minute. Repeat with remaining buns.".into(),
                        ],
                        text: vec![
                            "Toast half of the buns, cut side down, in skillet until lightly golden, about 1 minute. Repeat with remaining buns.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestfulkitchen.com/smash-burger-recipe/#wprm-recipe-24914-step-0-4".into(),
                        ],
                        name: vec![
                            "Increase heat to high.".into(),
                        ],
                        text: vec![
                            "Increase heat to high.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestfulkitchen.com/smash-burger-recipe/#wprm-recipe-24914-step-0-5".into(),
                        ],
                        name: vec![
                            "Add two beef balls to skillet; season generously with kosher salt. Smash beef balls down with a heavy duty spatula, using a potato masher to press down on top of the spatula for extra leverage, until very thin, about ½-inch thick. Cook, without moving, until bottom sides are crisp and browned, about 1 ½ minutes.".into(),
                        ],
                        text: vec![
                            "Add two beef balls to skillet; season generously with kosher salt. Smash beef balls down with a heavy duty spatula, using a potato masher to press down on top of the spatula for extra leverage, until very thin, about ½-inch thick. Cook, without moving, until bottom sides are crisp and browned, about 1 ½ minutes.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestfulkitchen.com/smash-burger-recipe/#wprm-recipe-24914-step-0-6".into(),
                        ],
                        name: vec![
                            "Press a few onion slices into burger patties with spatula. Scrape up and flip patty.".into(),
                        ],
                        text: vec![
                            "Press a few onion slices into burger patties with spatula. Scrape up and flip patty.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestfulkitchen.com/smash-burger-recipe/#wprm-recipe-24914-step-0-7".into(),
                        ],
                        name: vec![
                            "Place a slice of cheese over burger and continue to cook until cheese is melted and onions on bottom are griddled and golden, 30–60 seconds. Remove from griddle.".into(),
                        ],
                        text: vec![
                            "Place a slice of cheese over burger and continue to cook until cheese is melted and onions on bottom are griddled and golden, 30–60 seconds. Remove from griddle.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestfulkitchen.com/smash-burger-recipe/#wprm-recipe-24914-step-0-8".into(),
                        ],
                        name: vec![
                            "To assemble, spread 1 tablespoon burger sauce on cuts sides of buns (tops and bottoms). Cover bottom buns with pickle slices then top with burger patty. Add a few slices of raw onion, a couple of folded sheets of iceberg lettuce followed by the top bun.".into(),
                        ],
                        text: vec![
                            "To assemble, spread 1 tablespoon burger sauce on cuts sides of buns (tops and bottoms). Cover bottom buns with pickle slices then top with burger patty. Add a few slices of raw onion, a couple of folded sheets of iceberg lettuce followed by the top bun.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestfulkitchen.com/smash-burger-recipe/#wprm-recipe-24914-step-0-9".into(),
                        ],
                        name: vec![
                            "Wipe out skillet with paper towels before repeating smashing and cooking process with remaining beef balls, onions and cheese.".into(),
                        ],
                        text: vec![
                            "Wipe out skillet with paper towels before repeating smashing and cooking process with remaining beef balls, onions and cheese.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestfulkitchen.com/smash-burger-recipe/#wprm-recipe-24914-step-0-10".into(),
                        ],
                        name: vec![
                            "Serve burgers with pickle spears.".into(),
                        ],
                        text: vec![
                            "Serve burgers with pickle spears.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
            ],
            recipe_yield: vec![
                RecipeRecipeYieldFieldEnum::Text("4".into()),
                RecipeRecipeYieldFieldEnum::Text("4 burgers".into()),
            ],
            review: vec![
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "These are to die for!!! We cook them on our Blackstone griddle outside, so no mess on the stove. Love the crunchy edges, and do NOT skip the sauce, that’s the best part!!!".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into()),
                            ],
                            ..Default::default()
                        },
                    ],
                    date_published: vec!["2023-05-25".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("Dee")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "Got damn these burgers are good. Love the technique of pressing the onion into the patty. Keeping the lettuce intact with all the layers as you did gave the burger a nice crunch. The Kraft cheese put them over the top. Thank you!".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into()),
                            ],
                            ..Default::default()
                        },
                    ],
                    date_published: vec!["2023-05-23".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("kt")],
                    ..Default::default()
                },
            ],
            total_time: vec![DurationOrText::Text("PT15M".into())],
            url: vec!["https://zestfulkitchen.com/smash-burger-recipe/".into()],
            video: vec![
                RecipeVideoFieldEnum::Clip(
                    Clip {
                        r#type: AtType::VideoObject.to_opt(),
                        thumbnail_url: vec!["https://content.jwplatform.com/thumbs/HNPx6AFO-720.jpg".into()],
                        description: vec![ClipDescriptionFieldEnum::Text("beef, ground beef, burgers, sandwiches".into())],
                        name: vec!["Smashburgers".into()],
                        ..Default::default()
                    }.into(),
                ),
            ],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
