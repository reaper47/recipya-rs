use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
async fn test_allroadsleadtothekitchen_ok() -> Result<()> {
    let got = scrape(Website::AllRoadsLeadToTheKitchen, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            author: vec![RecipeAuthorFieldEnum::new_person(
                "Heather Schmitt-Gonzalez",
            )],
            cook_time: vec![DurationOrText::Text("PT1H".into())],
            description: vec![
                RecipeDescriptionFieldEnum::Text(
                    "Chicken wings smothered in a garlicky parmesan sauce are the perfect non-spicy wing offering (and sure to become a fast favorite).".into(),
                ),
            ],
            image: vec![
                RecipeImageFieldEnum::URL(
                    "https://blogger.googleusercontent.com/img/b/R29vZ2xl/AVvXsEhlrKfVQ_aQexgyJj2db3Ue3T0HJtkkeFee0l3jsYgxo9rHLtBtL4MHLKicvKGFnW18Dzq-UblnVXn0-J7cO2hz6RXILi_QeG4lGSLU4S3ileFQER8g1UZVkaec1Q52r7X_Y1uai7vezV6F/s1600/Garlic+Parmesan+Wings+recipe.jpg".into(),
                ),
            ],
            name: vec!["Garlic Parmesan Wings".into()],
            prep_time: vec![DurationOrText::Text("PT15M".into())],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text("2 to 2.5 pounds chicken wings (see here for ".into()),
                RecipeRecipeIngredientFieldEnum::Text("how to break down a chicken wing".into()),
                RecipeRecipeIngredientFieldEnum::Text(")".into()),
                RecipeRecipeIngredientFieldEnum::Text("vegetable oil, to coat".into()),
                RecipeRecipeIngredientFieldEnum::Text("sea salt, to taste".into()),
                RecipeRecipeIngredientFieldEnum::Text("garlic powder, to taste".into()),
                RecipeRecipeIngredientFieldEnum::Text("freshly ground black pepper, to taste".into()),
                RecipeRecipeIngredientFieldEnum::Text("4 ounces salted butter".into()),
                RecipeRecipeIngredientFieldEnum::Text("4 fat cloves minced garlic".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 teaspoon Italian seasoning".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 cup grated Parmesan cheese".into()),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Preheat oven to 400° F. Line a baking sheet with foil, then set a wire rack on top.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Place the broken down chicken wings in a gallon-sized ziploc baggie. Drizzle them with a light coating of vegetable oil, then season them with salt, garlic powder, and pepper (use enough to flavor them well). Zip the baggie shut and smoosh everything around so the wings are evenly coated.\u{a0}".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Tip them out onto the prepared baking sheet. Slide into the hot oven and bake for 50-60 minutes, or until the wings register 165° F on an instant-read thermometer and are as crispy as you like them on the outside. (Alternately, you could fry them.)".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "While the wings are in the oven, melt the butter, garlic cloves, and Italian seasoning together on the stovetop or in the microwave. Once melted, stir in the Parmesan cheese. Transfer to a bowl large enough to hold the wings.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "When the wings come out of the oven, carefully add them to the bowl with the sauce. Place another bowl upside down over that bowl, hold them together tightly with potholders, and shake to coat them in sauce.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Serve immediately.".into(),
                ),
            ],
            recipe_yield: vec![RecipeRecipeYieldFieldEnum::Text("4".into())],
            total_time: vec![DurationOrText::Text("PT1H15M".into())],
            url: vec![
                "https://www.allroadsleadtothe.kitchen/2019/12/garlic-parmesan-wings.html<number>0"
                    .into(),
            ],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
