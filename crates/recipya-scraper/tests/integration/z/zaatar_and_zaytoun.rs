use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
#[allow(clippy::too_many_lines)]
async fn test_zaatar_and_zaytoun_ok() -> Result<()> {
    let got = scrape(Website::ZaatarAndZaytoun, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            aggregate_rating: vec![AggregateRating::new(5.0, 1)],
            author: vec![RecipeAuthorFieldEnum::new_org("Zaatar and Zaytoun")],
            cook_time: vec![DurationOrText::Text("PT30M".into())],
            date_modified: vec!["2023-08-16T09:55:44+00:00".into()],
            date_published: vec!["2023-08-05T19:42:35+00:00".into()],
            description: vec![RecipeDescriptionFieldEnum::Text(
                "Spaghetti with sardines and black olives in a light tomato sauce".into(),
            )],
            keywords: vec![
                RecipeKeywordsFieldEnum::TextOrURL("Light".into()),
                RecipeKeywordsFieldEnum::TextOrURL("Pasta".into()),
                RecipeKeywordsFieldEnum::TextOrURL("Quick and Easy".into()),
            ],
            image: vec![
                RecipeImageFieldEnum::URL(
                    "https://zaatarandzaytoun.com/wp-content/uploads/2023/08/sardines.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://zaatarandzaytoun.com/wp-content/uploads/2023/08/sardines-500x500.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://zaatarandzaytoun.com/wp-content/uploads/2023/08/sardines-500x375.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://zaatarandzaytoun.com/wp-content/uploads/2023/08/sardines-480x270.jpg".into(),
                ),
            ],
            name: vec!["Pasta with Sardines and Olives".into()],
            recipe_category: vec!["Main Course".into()],
            recipe_cuisine: vec!["Lebanese".into(), "Mediterranean".into()],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::new_section(
                    "To make the tomato sauce",
                    &[
                        "4-6 tomatoes",
                        "½ teaspoon tomato concentrate",
                        "1 clove garlic whole",
                        "pinch dried oregano",
                        "salt to taste",
                        "drizzle mild olive oil",
                    ],
                ),
                RecipeRecipeIngredientFieldEnum::new_section(
                    "Other",
                    &[
                        "Spaghetti for 2 people approx 100g",
                        "1 tin sardines approx 75g",
                        "handful black olives",
                        "squeeze of lemon",
                        "salt to taste",
                    ],
                ),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::Text(
                    "In a medium pot, add the roughly chopped tomatoes, a drizzle of mild olive oil, tomato concentrate and a sprinkle of salt along with the clove of garlic. Bring to the boil on medium high heat for around 20 minutes".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Take out the garlic clove and blitz using a hand blender. Set aside".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Cook the spaghetti as per packet instructions using well salted boiling water".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "As the spaghetti is cooking, pit the olives and drain the sardines. Transfer ½ cup of tomato sauce to a deep pan and heat on low. 2 minutes before the pasta is done, transfer to the tomato sauce".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Add the sardines, olives, squeeze of lemon and tiny sprinkle of salt. Warm through for a few minutes, turning gently so as not to break up the sardines too much.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Taste to adjust any seasoning as necessary and transfer to a pasta bowl. Drizzle on optional extra virgin olive oil or a sprinkle of cayenne pepper".into(),
                ),
            ],
            recipe_yield: vec![RecipeRecipeYieldFieldEnum::Text("2".into())],
            review: vec![
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec!["I find your tips very useful thank you".into()],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published: vec!["2023-08-05".into()],
                    author: vec![
                        ReviewAuthorFieldEnum::Organization(
                            Organization {
                                r#type: AtType::Person.to_opt(),
                                name: vec!["Sarina".into()],
                                ..Default::default()
                            },
                        ),
                    ],
                    ..Default::default()
                },
            ],
            url: vec!["https://zaatarandzaytoun.com/sardines/".into()],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
