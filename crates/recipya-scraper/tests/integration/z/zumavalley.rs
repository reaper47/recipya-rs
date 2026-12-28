use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
async fn test_zumavalley_ok() -> Result<()> {
    let got = scrape(Website::ZumaValley, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            description: vec![RecipeDescriptionFieldEnum::Text(
                "Enjoy this flavorful coconut fruit smoothie anytime of day!".into(),
            )],
            image: vec![RecipeImageFieldEnum::URL("https://zumavalley.com/cdn/shop/articles/RecipeImages_Smoothie_Berry_53814d59-0db1-46ff-b5eb-2fa8f8ff9e95.png?v=1787653608".into())],
            name: vec!["Delicious Coconut Berries Smoothie".into()],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text("½ cup (1 pack) Zuma Valley Coconut Meat".into()),
                RecipeRecipeIngredientFieldEnum::Text("⅜ cup (1 pack) Zuma Valley Cold-Pressed Coconut Cream".into()),
                RecipeRecipeIngredientFieldEnum::Text("⅜ cup coconut water".into()),
                RecipeRecipeIngredientFieldEnum::Text("⅝ cup frozen raspberries".into()),
                RecipeRecipeIngredientFieldEnum::Text("¼ cup frozen blueberries".into()),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::Text("Blend it all ingredients.".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Top with extra berries, Zuma Valley Coconut Meat, and a drizzle of Zuma Valley Coconut Cream on top!".into(),
                ),
            ],
            url: vec!["https://zumavalley.com/blogs/smoothies-bowls/coconut-mango-smoothie-bowl<number>0".into()],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
