use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
async fn test_zarskitchen_ok() -> Result<()> {
    let got = scrape(Website::Zarskitchen, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            aggregate_rating: vec![AggregateRating {
                r#type: AtType::AggregateRating.to_opt(),
                rating_value: vec![AggregateRatingRatingValueFieldEnum::Text("5.0".into())],
                review_count: vec![1],
                ..Default::default()
            }],
            author: vec![RecipeAuthorFieldEnum::new_org("Zarina")],
            cook_time: vec![DurationOrText::Text("PT".into())],
            date_published: vec!["2021-04-13".into()],
            description: vec![RecipeDescriptionFieldEnum::Text("Wild Garlic Pesto".into())],
            image: vec![RecipeImageFieldEnum::URL(
                "https://zarskitchen.com/wp-content/uploads/2021/04/Zars-Kitchen-Recipe-10.jpg".into(),
            )],
            keywords: vec![RecipeKeywordsFieldEnum::TextOrURL(
                "Wild Garlic Pesto".into(),
            )],
            name: vec!["Wild Garlic Pesto".into()],
            nutrition: vec![
                NutritionInformation {
                    calories: vec![Energy::new("200")],
                    fat_content: vec![Mass::new("20 grams"),
                    ],
                    r#type: AtType::NutritionInformation.to_opt(),
                    ..Default::default()
                },
            ],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text(
                    "75g wild garlic".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "150g parmesan, grated".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "100g rocket".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "100g toasted pine nuts".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 lemon juiced ".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "150ml olive oil".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "Salt, Pepper &amp; chilli flakes to taste.".into(),
                ),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Place all your ingredients in a food processor until you get your desired consistency, add more olive oil if needed.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Any leftovers can be kept in the fridge for up to a week in a clean jar, just top with a little oil to create a seal.".into(),
                ),
            ],
            recipe_category: vec!["Pasta".into()],
            recipe_cuisine: vec!["European".into()],
            recipe_yield: vec![RecipeRecipeYieldFieldEnum::Text("4".into())],
            prep_time: vec![DurationOrText::Text("PT10M".into())],
            total_time: vec![DurationOrText::Text("PT".into())],
            url: vec!["https://zarskitchen.com/wild-garlic-pesto/".into()],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
