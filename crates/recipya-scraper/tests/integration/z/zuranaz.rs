use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
async fn test_zuranaz_ok() -> Result<()> {
    let got = scrape(Website::Zuranaz, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            author: vec![RecipeAuthorFieldEnum::new_person("Zurana Masud")],
            date_published: vec!["2021-02-17".into()],
            image: vec![RecipeImageFieldEnum::URL(
                "https://zuranazrecipe.com/wp-content/uploads/2021/02/nutella-donut-3-575x262.png"
                    .into(),
            )],
            name: vec!["Nutella Donut l Stuffed Nutella Doughnut Melt In Mouth".into()],
            recipe_category: vec![
                "Appetizers & Snacks".into(),
                "Desserts, Mishty/Sweets".into(),
                "World Recipes".into(),
            ],
            keywords: vec![
                RecipeKeywordsFieldEnum::TextOrURL("nutella donut".into()),
                RecipeKeywordsFieldEnum::TextOrURL("stuffed nutella doughnut".into()),
            ],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text(
                    "flour/all Purpose Flour/Maida  - 3 cups (360 gram)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text("sugar  - 1/4 cup (50 gram)".into()),
                RecipeRecipeIngredientFieldEnum::Text("salt  - 1/2 tsp".into()),
                RecipeRecipeIngredientFieldEnum::Text("Instant Yeast/dry yeast  - 1 tbs".into()),
                RecipeRecipeIngredientFieldEnum::Text("one egg  - (substitute: 1/4 cup milk)".into()),
                RecipeRecipeIngredientFieldEnum::Text("butter  - 2 tbs".into()),
                RecipeRecipeIngredientFieldEnum::Text("vanilla   - 1/2 tsp".into()),
                RecipeRecipeIngredientFieldEnum::Text("milk  - 1 cup".into()),
                RecipeRecipeIngredientFieldEnum::Text("nutella  - 250 gram".into()),
                RecipeRecipeIngredientFieldEnum::Text(
                    "powder sugar/icing sugar  - as needed for coating".into(),
                ),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::Text(
                    "in a bowl sieve flour , then mix sugar, salt and yeast.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "whisk together egg, milk, butter and vanilla essence.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text("mix and knead to a soft dough.".into()),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "knead the dough for 6 to 8 minutes, until it's smooth & soft.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "place the dough in a greased bowl, cover and let it rise for one hour , until doubled in bulk.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "divide the dough into 16 individual parts. make smooth round shape 16 balls .(weight: 42 gram per ball)".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "place the ball on a parchment paper and lightly press the every ball.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "cover and rest them for 30 minutes to an hour, until doubled.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text("heat the oil in a heavy frying pan.".into()),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "carefully placed the doughnuts in the oil 2 or 3 at a time and fry until golden brown.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "turn over and cook the second side; each side should take no more than a minute.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "remove from the oil with a slotted spoon and drain on absorbent paper.".into(),
                ),
                RecipeRecipeInstructionsFieldEnum::Text(
                    "fill the doughnuts with nutella, using your choice of sugar topping or glaze.".into(),
                ),
            ],
            url: vec!["https://zuranazrecipe.com/?p=7861<number>0".into()],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
