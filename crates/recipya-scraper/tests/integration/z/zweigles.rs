use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
async fn test_zweigles_ok() -> Result<()> {
    let got = scrape(Website::Zweigles, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            author: vec![RecipeAuthorFieldEnum::Text("Zweigles".into())],
            cook_time: vec![DurationOrText::Text("PT20M".into())],
            date_published: vec!["2023-08-11".into()],
            description: vec![RecipeDescriptionFieldEnum::Text("Want a hearty and comforting meal you can make in 35 minutes? This Polish Kielbasa Sheet Pan and Potatoes is your answer. Heat up some sauerkraut or throw together a salad to go with your sausage and potatoes and enjoy!".into())],
            image: vec![
                RecipeImageFieldEnum::URL(
                    "https://zweigles.com/wp-content/uploads/2023/08/20230802_151648-scaled.jpg".into(),
                ),
            ],
            name: vec!["Polish Kielbasa Sheet Pan and Potatoes".into()],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 lb Zweigle’s Smoked Polish Kielbasa".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1.5 lb potatoes (Yukon gold tastes best)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 large white onion".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "Seasoning (paprika, garlic powder, kosher salt, black pepper)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "2 tbsp olive oil".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "2 tbsp fresh Italian parsley".into(),
                ),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::Text(
                    "1. Preheat oven to 400° and line a baking sheet with parchment paper.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "2. Chop potatoes into uniform small pieces, place in a bowl and cover with water. Microwave until potatoes are soft enough to pierce with a fork. Drain and rinse.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "3. Roughly chop onion and add to large bowl.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "4. Cut Polish Kielbasa into 1 inch diagonal pieces and add to bowl.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "5. Add potatoes to the bowl and add seasoning and olive oil. Stir to coat and spread out an even layer on the baking sheet.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "6. Bake until sausage and potatoes are browned (around 20 mins).".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "7. Garnish with sour cream and chopped Italian parsley.".into(),
                ),
            ],
            recipe_yield: vec![RecipeRecipeYieldFieldEnum::Text("4 Servings".into())],
            total_time: vec![DurationOrText::Text("PT35M".into())],
            url: vec!["https://zweigles.com/recipes/polish-kielbasa-sheet-pan-and-potatoes/".into()],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
