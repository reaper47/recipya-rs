use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
async fn test_zenkimchi_ok() -> Result<()> {
    let got = scrape(Website::ZenKimchi, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            author: vec![RecipeAuthorFieldEnum::new_org("Joe McPherson")],
            cook_time: vec![DurationOrText::Text("PT1H0M".into())],
            description: vec![RecipeDescriptionFieldEnum::Text("Korean Pork Belly Recipe".into())],
            image: vec![
                RecipeImageFieldEnum::URL(
                    "https://zenkimchi.com/wp-content/uploads/2020/10/Pork-Belly-250x250.png".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://zenkimchi.com/wp-content/uploads/2020/10/Pork-Belly-198x164.png".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://zenkimchi.com/wp-content/uploads/2020/10/Pork-Belly-320x200.png".into(),
                ),
            ],
            name: vec!["Korean Pork Belly Recipe".into()],
            prep_time: vec![DurationOrText::Text("PT0H15M".into())],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text("Ingredients for the pork belly\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("3/4 cup sliced ginger root (about 10 inches before slicing)\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("3 tablespoons Korean soybean paste (doenjang, see FAQs)\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 large onion, cut into quarters\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("4 scallions, sliced\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("6 garlic cloves, mashed in a garlic press or finely diced\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 tablespoons honey\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 teaspoon Korean chili paste (gochujang, see FAQs)\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 1/2 pounds pork belly, with the skin on (you want that tasty crackling!)\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("Water (to cover half the meat)\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("Ingredients for the pickled radish\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 cups Korean white radish (peeled and sliced finely)\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 tablespoons rice vinegar, or Korean apple vinegar (or rice vinegar)\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 tablespoons sugar\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 teaspoons ground Szechuan chili peppers\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 clove garlic, mashed in a press or finely diced\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 teaspoons kosher salt\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("Ingredients for the sauce\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 tablespoons Korean soybean paste (doenjang)\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 tablespoon Korean chili paste (gochujang)\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 tablespoon mirin\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 teaspoon sesame oil\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 clove garlic, mashed in a garlic press or finely diced\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 teaspoons sesame seeds\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("Serving ingredients\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("Steamed sweet rice\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("Whole green or red leaf lettuce\r".into()),
                RecipeRecipeIngredientFieldEnum::Text("Perilla leaves (optional)".into()),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::Text("Preheat the oven to 400 degrees F (200 degrees C).\r".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Slice the pork belly into equal-sized chunks (about 20 pieces).\r".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Put the pork belly into your Dutch oven along with the remaining pork belly ingredients. Add sufficient water to cover half the height of the meat.\r".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Cook in the oven, covered, for one hour, then reduce the heat to 200 degrees F (93 degrees C). If your oven doesn't go this low, use the lowest temperature possible.\r".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Leave it to cook for an additional 4-6 hours or till it's nice and tender.\r".into()),
                RecipeRecipeInstructionsFieldEnum::Text("While the meat is cooking, prepare the pickled radish by combining all ingredients in a bowl. Cover the bowl and refrigerate till ready to serve.\r".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Mix all the sauce ingredients in another bowl, and leave to one side (no need to refrigerate).\r".into()),
                RecipeRecipeInstructionsFieldEnum::Text("When the meat is almost done, steam your rice (see below for how to do that).\r".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Prepare the lettuce and perilla leaves by washing and drying them. Share them evenly between each plate, forming a bed of leaves for each person.\r".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Once the meat is finished, take it from the oven and let it sit for a few minutes before slicing it into bite-sized chunks.\r".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Serve your pork belly on top of the leaves with the rice on the side.\r".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Any leftover pork belly will keep for two to three months if you freeze it (make sure to use airtight freezer containers), or for up to five days in the refrigerator.".into()),
            ],
            recipe_category: vec!["Featured".into()],
            recipe_cuisine: vec!["Korean".into()],
            recipe_yield: vec![RecipeRecipeYieldFieldEnum::Text("4 persons".into())],
            total_time: vec![DurationOrText::Text("PT1H15M".into())],
            url: vec!["https://zenkimchi.com/featured/korean-pork-belly-recipe/".into()],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
