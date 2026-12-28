use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
async fn test_acecanning_ok() -> Result<()> {
    let got = scrape(Website::AceCanning, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            image: vec![RecipeImageFieldEnum::URL(
                "http://www.acecanning.com/web/wp-content/uploads/2019/12/Puff.jpg".into(),
            )],
            name: vec!["HOMESOY Raspberry Cream Puff".into()],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::ItemList(ItemList {
                    r#type: AtType::ItemList.to_string(),
                    item_list_element: vec![
                        ItemListItemListElementFieldEnum::Text("Daisy Margarine 75gm".into()),
                        ItemListItemListElementFieldEnum::Text("Brown Sugar 95gm".into()),
                        ItemListItemListElementFieldEnum::Text("All Purpose Flour 95gm".into()),
                        ItemListItemListElementFieldEnum::Text("Red Colouring".into()),
                    ],
                    name: vec!["For Topping".into()],
                    number_of_items: vec![4],
                    ..Default::default()
                }),
                RecipeRecipeIngredientFieldEnum::ItemList(ItemList {
                    r#type: AtType::ItemList.to_string(),
                    item_list_element: vec![
                        ItemListItemListElementFieldEnum::Text(
                            "HOMESOY No Sugar Added 250ml".into(),
                        ),
                        ItemListItemListElementFieldEnum::Text("Daisy Margarine 125gm".into()),
                        ItemListItemListElementFieldEnum::Text("All Purpose Flour 180gm".into()),
                        ItemListItemListElementFieldEnum::Text("Eggs 225gm".into()),
                        ItemListItemListElementFieldEnum::Text(
                            "HOMESOY No Sugar Added 1800ml".into(),
                        ),
                        ItemListItemListElementFieldEnum::Text("Egg Yolk 440gm".into()),
                        ItemListItemListElementFieldEnum::Text("Sugar 360gm".into()),
                        ItemListItemListElementFieldEnum::Text("Custard Powder 160gm".into()),
                        ItemListItemListElementFieldEnum::Text("Unsalted Butter 100gm".into()),
                        ItemListItemListElementFieldEnum::Text(
                            "Raspberry Puree (optional) 200gm".into(),
                        ),
                    ],
                    name: vec!["For Choux Pastry".into()],
                    number_of_items: vec![10],
                    ..Default::default()
                }),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::ItemList(ItemList {
                    item_list_element: vec![
                        ItemListItemListElementFieldEnum::Text("Mix all ingredients until uniform.".into()),
                        ItemListItemListElementFieldEnum::Text("Roll dough to 2mm thickness, put in chiller until harden.".into()),
                        ItemListItemListElementFieldEnum::Text("Cut dough into 3cm round shapes and keep in the freezer for later use.".into()),
                    ],
                    name: vec!["For Topping".into()],
                    number_of_items: vec![3],
                    ..Default::default()
                }.into()),
                RecipeRecipeInstructionsFieldEnum::ItemList(ItemList {
                    name: vec!["For Choux Pastry".into()],
                    number_of_items: vec![0],
                    ..Default::default()
                }.into()),
            ],
            url: vec![
                "http://www.acecanning.com/web/recipe_post/raspberry-cream-puff/<number>0".into(),
            ],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
