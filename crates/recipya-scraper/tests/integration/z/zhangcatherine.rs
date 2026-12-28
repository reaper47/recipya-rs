use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
#[allow(clippy::too_many_lines)]
async fn test_zhangcatherine_ok() -> Result<()> {
    let got = scrape(Website::ZhangCatherine, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            author: vec![RecipeAuthorFieldEnum::new_org("Catherine Zhang")],
            cook_time: vec![DurationOrText::Text("PT15M".into())],
            cooking_method: vec!["Intermediate".into()],
            date_published: vec!["2022-06-02".into()],
            description: vec![RecipeDescriptionFieldEnum::Text("Crisp and chewy French macaron shells filled with a sweet and nutty pistachio cream, the only pistachio macarons you'll need".into())],
            image: vec![
                RecipeImageFieldEnum::URL("https://zhangcatherine.com/wp-content/uploads/2022/06/pistachio-macaron-225x225.jpg".into()),
                RecipeImageFieldEnum::URL("https://zhangcatherine.com/wp-content/uploads/2022/06/pistachio-macaron-260x195.jpg".into()),
                RecipeImageFieldEnum::URL("https://zhangcatherine.com/wp-content/uploads/2022/06/pistachio-macaron-320x180.jpg".into()),
                RecipeImageFieldEnum::URL("https://zhangcatherine.com/wp-content/uploads/2022/06/pistachio-macaron.jpg".into()),
            ],
            keywords: vec![RecipeKeywordsFieldEnum::TextOrURL("Pistachio, macaron, french, cookie, almond meal, buttercream".into())],
            name: vec!["Pistachio Macaron Recipe".into()],
            nutrition: vec![NutritionInformation {
                calories: vec![Energy::new("283 calories")],
                carbohydrate_content: vec![Mass::new("20.8 g")],
                cholesterol_content: vec![Mass::new("22.1 mg")],
                fat_content: vec![Mass::new("19.2 g")],
                fiber_content: vec![Mass::new("3 g")],
                protein_content: vec![Mass::new("6.8 g")],
                r#type: Some("nutritionInformation".into()),
                saturated_fat_content: vec![Mass::new("6 g")],
                serving_size: vec!["1 cookie".into()],
                sodium_content: vec![Mass::new("1636.9 mg")],
                sugar_content: vec![Mass::new("15.6 g")],
                trans_fat_content: vec![Mass::new("0 g")],
                ..Default::default()
            }],
            prep_time: vec![DurationOrText::Text("PT15M".into())],
            recipe_category: vec!["Cookie".into()],
            recipe_cuisine: vec!["French".into()],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text("75 g Almond meal".into()),
                RecipeRecipeIngredientFieldEnum::Text("68 g Icing sugar".into()),
                RecipeRecipeIngredientFieldEnum::Text("56 g Egg whites".into()),
                RecipeRecipeIngredientFieldEnum::Text("56 g White sugar".into()),
                RecipeRecipeIngredientFieldEnum::Text("Green powdered or gel food colouring".into()),
                RecipeRecipeIngredientFieldEnum::Text("100g Unsalted butter, softened".into()),
                RecipeRecipeIngredientFieldEnum::Text("50g Cream cheese, softened".into()),
                RecipeRecipeIngredientFieldEnum::Text("50g Pistachios, finely ground".into()),
                RecipeRecipeIngredientFieldEnum::Text("50g White sugar".into()),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::ItemList(ItemList {
                    r#type: "HowToSection".into(),
                    name: vec!["Macaron Shells".into()],
                    item_list_element: vec![
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-1".into()],
                            text: vec!["In a medium sized bowl sieve the almond meal and powdered sugar together".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-2".into()],
                            text: vec!["If there are large chunks of almond meal remaining in the sieve dispose of them".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-3".into()],
                            text: vec!["In a large clean bowl add the egg whites, and using an electric mixer beat until foamy".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-4".into()],
                            text: vec!["Slowly add the sugar and beat until stiff peaks".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-5".into()],
                            text: vec!["Fold the sieved almond meal and powdered sugar into the meringue in 2 additions, scraping around the bowl and down the centre".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-6".into()],
                            text: vec!["Continue until you notice that the lines that form when the batter falls back into the bowl slowly start to disappear".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-7".into()],
                            text: vec!["Transfer to a piping bag fitted with a round tip and pipe out 1.5inch circles".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-8".into()],
                            text: vec!["Allow to dry for 1-2 hours, or until the surface is matte and dry".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-9".into()],
                            text: vec!["Bake in a preheated oven at 140°C for 13-15 minutes (I find that it&amp;#8217;s usually done at 13, but it depends on your oven so make sure to check! If you give your macarons a wiggle they shouldn&amp;#8217;t be moving, that&amp;#8217;s when they&amp;#8217;re ready)".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-10".into()],
                            text: vec!["Remove from oven and let cool".into()],
                            ..Default::default()
                        }),
                    ],
                    ..Default::default()
                }.into()),
                RecipeRecipeInstructionsFieldEnum::ItemList(ItemList {
                    r#type: "HowToSection".into(),
                    name: vec!["Pistachio Buttercream".into()],
                    item_list_element: vec![
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-11".into()],
                            text: vec!["Combine pistachios and sugar in a food processor and blitz until a smooth paste (this will take some time)".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-12".into()],
                            text: vec!["Beat the butter and cream cheese together with an electric mixer or stand mixer, until light and fluffy".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-13".into()],
                            text: vec!["Add the pistachio paste and whisk until smooth".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-14".into()],
                            text: vec!["Transfer to a piping bag fitted with a round tip".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-15".into()],
                            text: vec!["Match similar sized macaron shells with each other".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-16".into()],
                            text: vec!["On the flat side of one shell pipe a large dollop of buttercream".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-17".into()],
                            text: vec!["Top with a matching shell".into()],
                            ..Default::default()
                        }),
                        ItemListItemListElementFieldEnum::ListItem(ListItem {
                            r#type: AtType::HowToStep.to_opt(),
                            url: vec!["https://zhangcatherine.com/pistachio-macarons/#instruction-step-18".into()],
                            text: vec!["Place in airtight container in the fridge for a day to mature (gives deeper flavour and chewy texture!)".into()],
                            ..Default::default()
                        }),
                    ],
                    ..Default::default()
                }.into()),
            ],
            recipe_yield: vec![RecipeRecipeYieldFieldEnum::Text("12".into())],
            total_time: vec![DurationOrText::Text("PT30M".into())],
            url: vec!["https://zhangcatherine.com/pistachio-macarons/".into()],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
