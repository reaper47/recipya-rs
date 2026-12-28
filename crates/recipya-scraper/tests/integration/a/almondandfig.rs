use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
async fn test_almondandfig_ok() -> Result<()> {
    let got = scrape(Website::AlmondAndFig, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            description: vec![
                RecipeDescriptionFieldEnum::Text(
                    "Golden, crisp, and filled with spinach and feta — these phyllo cigars are a beloved staple in my kitchen. Our mothers and grandmothers always keep a stash of ma‘ajanat (savory pastries) in the freezer, ready to bake when guests arrive unexpectedly. Some are made with cheese, meat or savory vegetable fillings. Spinach, a winter crop in Palestine, finds its way into comforting stews, fresh salads, and flaky pastries like this — a simple gesture of warmth and hospitality shared around the table.".into(),
                ),
            ],
            image: vec![
                RecipeImageFieldEnum::URL(
                    "https://images.squarespace-cdn.com/content/v1/65a8c83ff8fd7a06122db371/7e12b7ad-e42a-44b2-b961-8ec4f0f461b5/dc207f_33e0a2f9eac34fcbb9d9d15d7d35d5ea%7Emv2.jpg".into(),
                ),
            ],
            name: vec!["Baked Spinach and feta phyllo cigars".into()],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::new_section("", &[
                        "1 package frozen phyllo dough thawed For the filling",
                        "1 bag frozen spinach thawed",
                        "1 cup crumbled feta",
                        "1 red onion minced (you can sautée it or leave it raw)",
                        "Salt and pepper to taste",
                        "A few grates of fresh nutmeg",
                        "Zest of one Lemon",
                        "2 tsp sumac",
                        "2 tbls pine nuts Nigella seeds or sesame seeds and flaky salt (optional)",
                        "Olive oil for brushing",
                ]),
                RecipeRecipeIngredientFieldEnum::new_section("Dipping Sauce", &[
                        "1 cup Greek yogurt",
                        "1/4 cup crumbled feta",
                        "Juice and zest of one Lemon",
                        "A drizzle of olive oil",
                       "Whirl all ingredients in a blender or a mixer until smooth and fluffy",
                ])
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Filling: Squeeze the spinach until all the water comes out you can do that using a couple of paper towels. Add salt, pepper, nutmeg, sumac, feta, pine nuts, onions, lemon zest.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Take 1 sheet of filo dough (make sure to cover the remaining sheets with a clean kitchen towel to prevent them from drying)".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Cut the sheet of phyllo into 3 even strips and brush with olive oil.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Fold each strip in half creating a double layer.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Place one teaspoon of the filling along the short side of the rectangle and roll creating a cigar ha!".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Brush the top with olive oil and add a sprinkle of nigella seeds and flaky salt on top if you want to be fancy u know.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Brush, fill, roll and repeat until you are done it goes by so fast.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Line the cigars in a parchment lined baking sheet and bake in a 350 oven for about 20 min until golden and crisp.".into(),
                ),
            ],
            url: vec![
                "https://www.almondandfig.com/baked-spinach-and-feta-phyllo-cigars<number>0".into(),
            ],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
