use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
#[allow(clippy::too_many_lines)]
async fn test_zabihahalal_ok() -> Result<()> {
    let got = scrape(Website::ZabihaHalal, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            author: vec![RecipeAuthorFieldEnum::Organization(Organization {
                r#type: AtType::Person.to_opt(),
                name: vec!["Maple Lodge Farms".into()],
                ..Default::default()
            })],
            date_published: vec!["2020-01-29".into()],
            description: vec![RecipeDescriptionFieldEnum::Text(
                "&lt;p&gt;BBQ chicken breast is the best thing to happen to pizza since mozzarella cheese. And topped with bell peppers and red onion? Fuhgeddaboudit!&lt;/p&gt; ".into(),
            )],
            image: vec![RecipeImageFieldEnum::URL("https://zabihahalal.com/wp-content/uploads/2023/06/BBQ-Chicken-Pizza-004-1-650x650-1-150x150.jpg".into())],
            keywords: vec![RecipeKeywordsFieldEnum::TextOrURL("BBQ Chicken Pizza".into())],
            name: vec!["BBQ Chicken Pizza".into()],
            nutrition: vec![
                    NutritionInformation {
                        serving_size: vec!["2".into()],
                        r#type: AtType::NutritionInformation.to_opt(),
                        ..Default::default()
                    },
                ],
            prep_time: vec![DurationOrText::Text("PT60M".into())],
            recipe_yield: vec![RecipeRecipeYieldFieldEnum::Text("2".into())],
            recipe_ingredient: vec![
                    RecipeRecipeIngredientFieldEnum::Text("1 piece Boneless, Skinless Chicken Breasts".into()),
                    RecipeRecipeIngredientFieldEnum::Text("Salt & pepper".into()),
                    RecipeRecipeIngredientFieldEnum::Text("1/2 tsp dried oregano".into()),
                    RecipeRecipeIngredientFieldEnum::Text("1/2 tsp dried basil".into()),
                    RecipeRecipeIngredientFieldEnum::Text("1/2 tsp garlic powder".into()),
                    RecipeRecipeIngredientFieldEnum::Text("Pizza".into()),
                    RecipeRecipeIngredientFieldEnum::Text("1 pre-baked pizza crust".into()),
                    RecipeRecipeIngredientFieldEnum::Text("1 cup barbecue sauce".into()),
                    RecipeRecipeIngredientFieldEnum::Text("1/2 cup sliced red bell peppers".into()),
                    RecipeRecipeIngredientFieldEnum::Text("1 cup chopped red onion".into()),
                    RecipeRecipeIngredientFieldEnum::Text("2 cups shredded Colby-Monterey Jack cheese".into()),
                ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        text: vec![
                            "1. Grilled Chicken".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        text: vec![
                            "2. Mix together all seasonings in mixing bowl.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        text: vec![
                            "3. Add seasonings to both sides of the raw Zabiha Halal Boneless, Skinless Chicken Breasts".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        text: vec![
                            "4. Spray grill pan with cooking spray, and preheat on the stovetop over medium high heat for about one minute.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        text: vec![
                            "5.Place the chicken breasts on the hot grill pan.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        text: vec![
                            "6. Cook 6 minutes on each side or until done.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        text: vec![
                            "7. Pizza- Preheat oven to 350 degrees F".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        text: vec![
                            "8. Cut pre cooked chicken, red bell peppers and onions. Grate cheese.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        text: vec![
                            "9.Place pizza crust on a medium baking sheet. Spread barbecue sauce over the crust and top with cheese, chicken, onion and red bell peppers.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        text: vec![
                            "10.Bake in the preheated oven for 10 minutes or until cheese looks well melted.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
            ],
            suitable_for_diet: vec![RestrictedDietEnum::HalalDiet],
            url: vec!["https://zabihahalal.com/recipes/bbq-chicken-pizza/".into()],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
