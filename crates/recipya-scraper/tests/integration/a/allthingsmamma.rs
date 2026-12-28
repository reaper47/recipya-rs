use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
#[allow(clippy::too_many_lines)]
async fn test_allthingsmamma_ok() -> Result<()> {
    let got = scrape(Website::AllThingsMamma, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            aggregate_rating: vec![
                AggregateRating {
                    r#type: AtType::AggregateRating.to_opt(),
                    review_count: vec![
                        3,
                    ],
                    rating_count: vec![
                        23,
                    ],
                    rating_value: vec![
                        AggregateRatingRatingValueFieldEnum::Text(
                            "4.48".into(),
                        ),
                    ],
                    ..Default::default()
                },
            ],
            date_published: vec![
                "2020-12-16T06:00:00+00:00".into(),
            ],
            description: vec![
                RecipeDescriptionFieldEnum::Text(
                    "Million Dollar Dip is made with only 5 ingredients - mayonaise, cheddar cheese, bacon, green onions, and almonds.".into(),
                ),
            ],
            image: vec![
                RecipeImageFieldEnum::URL(
                    "https://www.allthingsmamma.com/wp-content/uploads/2020/12/million-dollar-dip.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://www.allthingsmamma.com/wp-content/uploads/2020/12/million-dollar-dip-500x500.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://www.allthingsmamma.com/wp-content/uploads/2020/12/million-dollar-dip-500x375.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://www.allthingsmamma.com/wp-content/uploads/2020/12/million-dollar-dip-480x270.jpg".into(),
                ),
            ],
            keywords: vec![
                RecipeKeywordsFieldEnum::TextOrURL(
                    "cheese, dip recipe, easy appetizer".into(),
                ),
            ],
            name: vec!["Million Dollar Dip".into()],
            nutrition: vec![NutritionInformation {
                calories: vec![Energy::new("526 kcal")],
                carbohydrate_content: vec![Mass::new("2 g")],
                cholesterol_content: vec![Mass::new("58 mg")],
                context: None,
                fat_content: vec![Mass::new("53 g")],
                fiber_content: vec![Mass::new("0.4 g")],
                protein_content: vec![Mass::new("10 g")],
                saturated_fat_content: vec![Mass::new("13 g")],
                serving_size: vec!["1 serving".into()],
                sodium_content: vec![Mass::new("587 mg")],
                sugar_content: vec![Mass::new("1 g")],
                r#type: AtType::NutritionInformation.to_opt(),
                trans_fat_content: vec![Mass::new("0.1 g")],
                unsaturated_fat_content: vec![Mass::new("38 g")],
            }],
            prep_time: vec![
                DurationOrText::Text(
                    "PT5M".into(),
                ),
            ],
            recipe_category: vec![
                "Appetizer".into(),
            ],
            recipe_cuisine: vec![
                "American".into(),
            ],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 3/4 cup mayonnaise".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "2 cups cheddar cheese (shredded)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "5 green onions (diced)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "5 slices bacon (cooked and chopped)".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1/4 cup almonds (slivered or sliced)".into(),
                ),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec!["https://www.allthingsmamma.com/million-dollar-dip/#wprm-recipe-36586-step-0-0".into()],
                        name: vec!["Combine".into()],
                        text: vec![
                            "Combine all of the ingredients into a bowl and mix until fully combined.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.allthingsmamma.com/million-dollar-dip/#wprm-recipe-36586-step-0-1".into(),
                        ],
                        name: vec![
                            "Chill".into(),
                        ],
                        text: vec![
                            "Refrigerate for at least 2 hours and enjoy with your favorite crackers.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
            ],
            recipe_yield: vec![
                RecipeRecipeYieldFieldEnum::Text(
                    "8".into(),
                ),
                RecipeRecipeYieldFieldEnum::Text(
                    "8 servings".into(),
                ),
            ],
            review: vec![
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "Looks good. Something like I would do for Thanksgiving and Christmas.".into(),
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
                    date_published: vec![
                        "2021-11-05".into(),
                    ],
                    author: vec![ReviewAuthorFieldEnum::new_org("Tammie Ann Weaver")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "Looks good. Something like I would do for Thanksgiving and Christmas.".into(),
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
                    date_published: vec![
                        "2021-11-05".into(),
                    ],
                    author: vec![ReviewAuthorFieldEnum::new_org("Tammie Weaver")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "Way to much mayo. I would start with 3/4 cup and add more if needed. Otherwise awesome dip.\r\nI put it on tortillas and rolled them and put in fridge until cold then sliced them in 1 inch rounds and severed with salsa. Very good.".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![
                                RatingRatingValueFieldEnum::Text("4".into()),
                            ],
                            ..Default::default()
                        },
                    ],
                    date_published: vec![
                        "2021-10-30".into(),
                    ],
                    author: vec![ReviewAuthorFieldEnum::new_org("Vicky")],
                    ..Default::default()
                },
            ],
            total_time: vec![
                DurationOrText::Text(
                    "PT125M".into(),
                ),
            ],
            url: vec![
                "https://www.allthingsmamma.com/million-dollar-dip/#wprm-recipe-container-36586"
                    .into(),
            ],
            video: vec![
                RecipeVideoFieldEnum::Clip(
                    Clip {
                        r#type: AtType::VideoObject.to_opt(),
                        thumbnail_url: vec![
                            "https://i.ytimg.com/vi/nwjs0Y6BMHo/hqdefault.jpg".into(),
                        ],
                        description: vec![
                            ClipDescriptionFieldEnum::Text(
                                "This Million Dollar Dip is made with just 5 simple ingredients: mayonnaise, cheddar cheese, bacon, green onions, and almonds. It’s the ultimate game-day or holiday appetizer that tastes amazing with crackers, pretzels, or fresh veggies.\n\nIngredients:\n1 3/4 cup mayonnaise\n2 cups cheddar cheese – shredded\n5 Green Onions – diced\n5 slices bacon – cooked and chopped\n1/4 cup Almonds – Slivered or sliced\n\nGet the full recipe:".into(),
                            ),
                        ],
                        name: vec![
                            "Million Dollar Dip #diprecipe #appetizerideas #gamedayfood".into(),
                        ],
                        creator: vec![
                            ClipCreatorFieldEnum::Organization(Organization {
                                r#type: AtType::Organization.to_opt(),
                                url: vec!["https://www.youtube.com/channel/UCL7--LBgoajZHhudimlAMsw".into()],
                                name: vec!["All Things Mamma Easy Recipes".into()],
                                ..Default::default()
                            })
                        ],
                        ..Default::default()
                    }.into(),
                ),
            ],
            author: vec![
                RecipeAuthorFieldEnum::Organization(Organization {
                    r#type: AtType::Person.to_opt(),
                    url: vec!["https://www.allthingsmamma.com/about-all-things-mamma/".into()],
                    name: vec!["Kasey Schwartz".into()],
                    ..Default::default()
                })
            ],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
