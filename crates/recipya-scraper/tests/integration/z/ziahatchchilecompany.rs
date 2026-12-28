use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
async fn test_ziahatchchilecompany_ok() -> Result<()> {
    let got = scrape(Website::ZiaHatchChileCompany, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            name: vec!["Hatch Green Chile Baked Spaghetti".into()],
            date_published: vec!["2025-12-22T17:41:39Z".into()],
            description: vec![RecipeDescriptionFieldEnum::Text("Looking for an easy way to feed a crowd? Our recipe for Hatch Green Chile Baked Spaghetti is a great way to upgrade the everyday pasta dish.".into())],
            image: vec![
                RecipeImageFieldEnum::URL(
                    "https://ziahatchchileco.com/cdn/shop/articles/DSC03444_E_1200x1200.jpg?v=1766425320".into(),
                ),
            ],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text(
                    "1/2 - full jar Zia Hatch Green Chile, strained".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 lb Spaghetti pasta".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 32oz jar Marinara Sauce of choice".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 large Yellow Onion, diced".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 lb Ground Beef (we recommend no more than 15% fat)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 cup Ricotta Cheese".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "2 cups Mozzarella Cheese, shredded".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 large Egg".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 cup Parmesan Cheese, grated".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "4-5 cloves Garlic, finely diced".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1/2 cup Basil Leaves, chopped".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 1/2 tsp dried Oregano".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 tsp dried Thyme or Rosemary".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1/2 tsp Red Pepper Flakes".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "Butter for greasing the pan".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "Olive oil for cooking the meat".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "Salt and pepper".into(),
                ),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::Text(
                    "In a large pot or dutch oven, heat oil over medium heat. Add onion and cook for 5-6 minutes until translucent. Add garlic, oregano, thyme, red pepper flakes, a couple teaspoons of salt and a few shakes / grinds of black pepper and cook 1-2 minutes until fragrant but make sure the garlic does not burn.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Add the beef and break up / stir constantly until browned, about 5 more minutes. Once cooked, turn off the heat, add the marinara sauce and Zia Hatch Green Chile and stir until combined.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Set aside and boil a pot of salted water and pre heat the oven to 350 degrees Fahrenheit. Once boiling, cook pasta until 1 minute less than al dente. Drain and add to the marinara / meat sauce and mix. Toss well.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "While water is boiling, crack an egg into a bowl and add ricotta, 1/2 of the parmesan cheese and mix / whisk until smooth.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Grease a 9 x 13 inch baking dish with butter. Transfer about half of the pasta into the baking dish and smooth into an even layer. Use a large spoon to drip the ricotta cheese mixture evenly over the layer, and then sprinkle 1 cup of the mozzarella as well. Add the rest of the pasta and smooth out again.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Cover baking dish with tin foil and cook in the oven for about 40 minutes. After 40 minutes, remove the tin foil, evenly sprinkle the remaining mozzarella and parmesan cheese and bake for another 5-10 minutes or so until the cheese has melted. If you want to brown the mozzarella cheese a bit, turn on the broiler for a minute or two toward the end, watching closely to make sure it does not burn.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Top with basil, cut into squares and serve warm.".into(),
                ),
            ],
            url: vec![
                "https://ziahatchchileco.com/blogs/recipes/hatch-green-chile-baked-spaghetti<number>0".into(),
            ],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
