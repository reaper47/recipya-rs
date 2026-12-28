use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
async fn test_alvaradostreetbakery_ok() -> Result<()> {
    let got = scrape(Website::AlvaradoStreetBakery, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            description: vec![
                RecipeDescriptionFieldEnum::Text(
                    "Grilled cheese grew up.\u{a0}Sweet fig butter, crisp green apple, and creamy brie - toasted on bread that can actually hold its own against bold flavors. Fancy enough for company, easy enough for a weeknight.".into(),
                ),
                RecipeDescriptionFieldEnum::Text(
                    "How To: Fig Butter".into(),
                ),
                RecipeDescriptionFieldEnum::Text(
                    "Add ½ cup dried turkish figs to a small blender with 2 tablespoons water and ¼ cup coconut\u{a0}sugar; blend until smooth.".into(),
                ),
            ],
            image: vec![
                RecipeImageFieldEnum::URL(
                    "https://www.alvaradostreetbakery.com/cdn/shop/articles/ALV-RecipeImages-Apple-Fig_4e647d79-c75d-4ce1-83e5-e3f7bf5cf4ba.jpg?v=1790116154".into(),
                ),
            ],
            name: vec![
                "Apple & Fig Butter Grilled Brie".into(),
            ],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text(
                    "2 slices of your favorite Alvarado Street Bakery Bread".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "2 tablespoons fig butter (store bought or home\u{ad}made)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "¼ green apple sliced thin".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "3 slices brie cheese (look for vegan/dairy\u{ad}free brie cheese if preferred)".into(),
                ),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::Text("Coat one side of each slice of bread with a small amount of cooking oil.".into()),
                RecipeRecipeInstructionsFieldEnum::Text("On the opposite side of one slice, spread on the fig butter, layer with apple and brie slices.".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Top with the other slice of bread and toast in a large skillet over medium heat for 3\u{ad}-5 minutes on each side. Enjoy!".into()),
            ],
            recipe_yield: vec![
                RecipeRecipeYieldFieldEnum::new_quantitative_value(1.0),
            ],
            url: vec![
                "https://www.alvaradostreetbakery.com/blogs/recipes/apple-fig-butter-grilled-brie<number>0"
                    .into(),
            ],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
