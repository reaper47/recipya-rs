use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
async fn test_argirobarbarigou_ok() -> Result<()> {
    let got = scrape(Website::ArgiroBarbarigou, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            cook_time: vec![DurationOrText::Text("PT15M".into())],
            prep_time: vec![DurationOrText::Text("PT5M".into())],
            description: vec![RecipeDescriptionFieldEnum::Text("Shrimp and saffron pilaf, one of the easiest Greek meals for fasting, an incredible dish worth trying | Argiro Barbarigou English Recipes".into())],
            image: vec![RecipeImageFieldEnum::URL("https://argirobarbarigou.com/wp-content/uploads/2018/05/Shrimp-and-saffron-pilaf.jpg".into())],
            keywords: vec![
                RecipeKeywordsFieldEnum::TextOrURL("Dairy Free".into()),
                RecipeKeywordsFieldEnum::TextOrURL("Gluten Free".into()),
                RecipeKeywordsFieldEnum::TextOrURL("Pescetarian".into()),
            ],
            name: vec!["Shrimp and saffron pilaf".into()],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text("¼ cup extra-virgin olive oil".into()),
                RecipeRecipeIngredientFieldEnum::Text("12 shelled prawns".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 clove of garlic".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 onion, diced".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 red bell pepper, diced".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 yellow red pepper, diced".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 cups long grain pilaf rice".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 tomatoes, chopped".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 tbsp. fresh parsley, chopped".into()),
                RecipeRecipeIngredientFieldEnum::Text("4 cups water".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 pinches of saffron powder or 3 threads".into()),
                RecipeRecipeIngredientFieldEnum::Text("Salt, freshly ground pepper".into()),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::Text("Heat the olive oil in a deep skillet and sauté the onion, garlic and peppers for 3-4 minutes.".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Careful they do not begin to turn brown.".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Add the rice and stir until shiny.".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Finish with the tomatoes and water.".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Season to taste, lower heat, partially cover and simmer for 10 -12 minutes on a low heat, until the rice begins to soften.".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Stir in the shrimp, parsley, and saffron, and simmer for a further 5 minutes.".into()),
            ],
            recipe_yield: vec![RecipeRecipeYieldFieldEnum::Text("4".into())],
            url: vec![
                "https://argirobarbarigou.com/recipes/shrimp-and-saffron-pilaf/<number>0".into(),
            ],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
