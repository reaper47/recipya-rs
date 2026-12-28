use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
async fn test_adultbar_ok() -> Result<()> {
    let got = scrape(Website::AdultBar, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            description: vec![RecipeDescriptionFieldEnum::Text("Copy Cat Cocktail shake licorice liqueur bottega apricot liqueur drillaud apricot juice ice licorice sticks black and served cold in a old fashioned glass.".into())],
            keywords: vec![
               RecipeKeywordsFieldEnum::TextOrURL(
                   "copy cat cocktail, licorice liqueur bottega, apricot liqueur drillaud, apricot juice, ice, licorice sticks black, 15% alcohol by volume, making cocktail".into(),
               ),
            ],
            image: vec![RecipeImageFieldEnum::URL("http://AdultBar.com.au/cocktails/images/cocktails/cocktails-old-fashioned-brown.png".into())],
            name: vec!["Copy Cat Cocktail".into()],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text("30 ml Licorice Liqueur Bottega".into()),
                RecipeRecipeIngredientFieldEnum::Text("30 ml Apricot Liqueur Drillaud".into()),
                RecipeRecipeIngredientFieldEnum::Text("30 ml Apricot Juice".into()),
                RecipeRecipeIngredientFieldEnum::Text("100 ml Ice".into()),
                RecipeRecipeIngredientFieldEnum::Text("Licorice Sticks Black".into()),
                RecipeRecipeIngredientFieldEnum::Text("15% Alcohol By Volume".into()),
                RecipeRecipeIngredientFieldEnum::Text("30 Proof".into()),
                RecipeRecipeIngredientFieldEnum::Text("1.1 Standard Drinks".into()),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::Text("Place half the ice into shaker.".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Place all the ingredients into shaker.".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Shake ingredients together until mixed.".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Pour all into glass.".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Top glass with ice.".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Drop in a licorice stick.".into()),
                RecipeRecipeInstructionsFieldEnum::Text("Bewitching".into()),
            ],
            recipe_yield: vec![
                RecipeRecipeYieldFieldEnum::Text("190".into()),
            ],
            url: vec!["http://adultbar.com.au/cocktails/How-To-Make-A/Elvin<number>0".into()],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
