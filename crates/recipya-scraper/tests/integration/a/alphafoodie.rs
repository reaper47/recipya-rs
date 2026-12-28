use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
#[allow(clippy::too_many_lines)]
async fn test_alphafoodie_ok() -> Result<()> {
    let got = scrape(Website::AlphaFoodie, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            aggregate_rating: vec![
                AggregateRating {
                    r#type: AtType::AggregateRating.to_opt(),
                    review_count: vec![
                        1,
                    ],
                    rating_count: vec![
                        1,
                    ],
                    rating_value: vec![
                        AggregateRatingRatingValueFieldEnum::Text(
                            "5".into(),
                        ),
                    ],
                    ..Default::default()
                },
            ],
            cook_time: vec![
                DurationOrText::Text(
                    "PT25M".into(),
                ),
            ],
            date_published: vec![
                "2026-02-12T15:54:25+00:00".into(),
            ],
            description: vec![RecipeDescriptionFieldEnum::Text(
                "These sheet pan chicken fajitas are bright, juicy, and perfect for weeknights. Toss, roast, and finish with lime for that fajita punch.".into(),
            )],
            image: vec![
                RecipeImageFieldEnum::URL(
                    "https://www.alphafoodie.com/wp-content/uploads/2026/02/sheet-pan-chicken-fajitas-1-of-1-2.jpeg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://www.alphafoodie.com/wp-content/uploads/2026/02/sheet-pan-chicken-fajitas-1-of-1-2-500x500.jpeg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://www.alphafoodie.com/wp-content/uploads/2026/02/sheet-pan-chicken-fajitas-1-of-1-2-500x375.jpeg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://www.alphafoodie.com/wp-content/uploads/2026/02/sheet-pan-chicken-fajitas-1-of-1-2-480x270.jpeg".into(),
                ),
            ],
            keywords: vec![
                RecipeKeywordsFieldEnum::TextOrURL(
                    "baked fajitas, one pan fajitas, oven fajitas, sheet pan fajitas".into(),
                ),
            ],
            name: vec!["Easy Sheet Pan Chicken Fajitas".into()],
            nutrition: vec![NutritionInformation {
                calories: vec![Energy::new("228 kcal")],
                carbohydrate_content: vec![Mass::new("22 g")],
                cholesterol_content: vec![Mass::new("36 mg")],
                context: None,
                fat_content: vec![Mass::new("9 g")],
                fiber_content: vec![Mass::new("3 g")],
                protein_content: vec![Mass::new("16 g")],
                saturated_fat_content: vec![Mass::new("2 g")],
                serving_size: vec!["1 serving".into()],
                sodium_content: vec![Mass::new("493 mg")],
                sugar_content: vec![Mass::new("5 g")],
                r#type: AtType::NutritionInformation.to_opt(),
                trans_fat_content: vec![Mass::new("0.01 g")],
                unsaturated_fat_content: vec![Mass::new("6 g")],
            }],
            prep_time: vec![
                DurationOrText::Text(
                    "PT5M".into(),
                ),
            ],
            recipe_category: vec![
                "Main".into(),
            ],
            recipe_cuisine: vec![
                "Mexican".into(),
            ],
            recipe_yield: vec![
                RecipeRecipeYieldFieldEnum::Text(
                    "6".into(),
                ),
            ],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text(
                    "3 chicken breasts (boneless skinless, cut into thin strips)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "3 bell peppers (mixed colors, cored and sliced)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 yellow onion (large, thinly sliced)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "2 tablespoons olive oil".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "2 tablespoons fajita seasoning (see homemade blend below or store‑bought)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "6-8 flour tortillas (small, warmed)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 lime (cut into wedges (plus more for serving))".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "¼ cup cilantro (chopped (plus more for serving))".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 cup Guacamole (for serving)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 cup pico de gallo (for serving)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 teaspoon chili powder".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "½ teaspoon smoked paprika".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "½ teaspoon ground cumin".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "½ teaspoon garlic powder".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "½ teaspoon onion powder".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "½ teaspoon fine sea salt".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "¼ teaspoon black pepper".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "¼ teaspoon dried oregano (optional)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "¼ teaspoon Cayenne pepper (optional)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "½ teaspoon sugar (optional)".into(),
                ),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.alphafoodie.com/sheet-pan-chicken-fajitas/#wprm-recipe-148738-step-0-0".into(),
                        ],
                        name: vec![
                            "Preheat the oven to 425°F and lightly oil a large rimmed sheet pan. Pat the chicken dry and slice against the grain. Slice the peppers and onion into similar thickness for even cooking.".into(),
                        ],
                        text: vec![
                            "Preheat the oven to 425°F and lightly oil a large rimmed sheet pan. Pat the chicken dry and slice against the grain. Slice the peppers and onion into similar thickness for even cooking.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.alphafoodie.com/sheet-pan-chicken-fajitas/#wprm-recipe-148738-step-0-1".into(),
                        ],
                        name: vec![
                            "Add the chicken, peppers, and onion to the pan. Drizzle with olive oil and sprinkle with the fajita seasoning. Toss to coat, then spread into a roomy single layer.".into(),
                        ],
                        text: vec![
                            "Add the chicken, peppers, and onion to the pan. Drizzle with olive oil and sprinkle with the fajita seasoning. Toss to coat, then spread into a roomy single layer.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.alphafoodie.com/sheet-pan-chicken-fajitas/#wprm-recipe-148738-step-0-2".into(),
                        ],
                        name: vec![
                            "Bake on the top rack for 20 to 25 minutes until the chicken is opaque and the vegetables are tender with caramelized edges. For more char, broil for 1 to 2 minutes at the end.".into(),
                        ],
                        text: vec![
                            "Bake on the top rack for 20 to 25 minutes until the chicken is opaque and the vegetables are tender with caramelized edges. For more char, broil for 1 to 2 minutes at the end.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.alphafoodie.com/sheet-pan-chicken-fajitas/#wprm-recipe-148738-step-0-3".into(),
                        ],
                        name: vec![
                            "Wrap the tortillas in foil and warm them in the oven during the last few minutes. Squeeze fresh lime over the fajitas, sprinkle with cilantro, and serve hot with guacamole and pico de gallo.".into(),
                        ],
                        text: vec![
                            "Wrap the tortillas in foil and warm them in the oven during the last few minutes. Squeeze fresh lime over the fajitas, sprinkle with cilantro, and serve hot with guacamole and pico de gallo.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
            ],
            review: vec![
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "Looks delicious!".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![
                                RatingRatingValueFieldEnum::Text("5".into()),
                            ],
                            ..Default::default()
                        },
                    ],
                    author: vec![ReviewAuthorFieldEnum::new_org("josh")],
                    date_published: vec![
                        "2026-02-17".into(),
                    ],
                    ..Default::default()
                },
            ],
            total_time: vec![
                DurationOrText::Text(
                    "PT30M".into(),
                ),
            ],
            url: vec!["https://www.alphafoodie.com/sheet-pan-chicken-fajitas/".into()],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
