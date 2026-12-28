use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
#[allow(clippy::too_many_lines)]
async fn test_zestysouthindiankitchen_ok() -> Result<()> {
    let got = scrape(Website::ZestSouthIndianKitchen, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            aggregate_rating: vec![AggregateRating {
                r#type: AtType::AggregateRating.to_opt(),
                rating_value: vec![AggregateRatingRatingValueFieldEnum::Text("5".into())],
                review_count: vec![21],
                rating_count: vec![21],
                ..Default::default()
            }],
            author: vec![RecipeAuthorFieldEnum::new_org("Swathi (Ambujom Saraswathy)")],
            cook_time: vec![DurationOrText::Text("PT45M".into())],
            date_published: vec!["2020-08-25T21:45:30+00:00".into()],
            description: vec![
                RecipeDescriptionFieldEnum::Text(
                    "Spicy Baked zucchini chips are&nbsp; healthy snack recipe that is loaded with flavor and crunch, yet light in calories! Just 5 ingredients and you can create amazing appetizer.".into(),
                ),
            ],
            image: vec![
                RecipeImageFieldEnum::URL(
                    "https://zestysouthindiankitchen.com/wp-content/uploads/2020/08/Spicy-Baked-Zucchini-chips.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://zestysouthindiankitchen.com/wp-content/uploads/2020/08/Spicy-Baked-Zucchini-chips-500x500.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://zestysouthindiankitchen.com/wp-content/uploads/2020/08/Spicy-Baked-Zucchini-chips-500x375.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://zestysouthindiankitchen.com/wp-content/uploads/2020/08/Spicy-Baked-Zucchini-chips-480x270.jpg".into(),
                ),
            ],
            keywords: vec![
                RecipeKeywordsFieldEnum::TextOrURL(
                    "baked zucchini chips, Spicy baked zucchini chips".into(),
                ),
            ],
            name: vec!["Spicy Baked Zucchini chips".into()],
            nutrition: vec![
                NutritionInformation {
                    calories: vec![
                        Energy::new("76 kcal"),
                    ],
                    carbohydrate_content: vec![
                        Mass::new("2 g"),
                    ],
                    fat_content: vec![
                        Mass::new("8 g"),
                    ],
                    fiber_content: vec![
                        Mass::new("1 g"),
                    ],
                    protein_content: vec![
                        Mass::new("1 g"),
                    ],
                    saturated_fat_content: vec![
                        Mass::new("1 g"),
                    ],
                    serving_size: vec![
                        "1 serving".into(),
                    ],
                    sodium_content: vec![
                        Mass::new("4 mg"),
                    ],
                    sugar_content: vec![
                        Mass::new("1 g"),
                    ],
                    r#type: AtType::NutritionInformation.to_opt(),
                    ..Default::default()
                },
            ],
            prep_time: vec![DurationOrText::Text("PT5M".into())],
            recipe_category: vec!["Appetizer".into()],
            recipe_cuisine: vec!["American".into()],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestysouthindiankitchen.com/spicy-baked-zucchini-chips/#wprm-recipe-16521-step-0-0".into(),
                        ],
                        name: vec![
                            "Preheat the oven to 425 F . Line two baking sheets with parchment paper.".into(),
                        ],
                        text: vec![
                            "Preheat the oven to 425 F . Line two baking sheets with parchment paper.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestysouthindiankitchen.com/spicy-baked-zucchini-chips/#wprm-recipe-16521-step-0-1".into(),
                        ],
                        name: vec![
                            "Thinly slice the zucchini with a knife or mandolin.".into(),
                        ],
                        text: vec![
                            "Thinly slice the zucchini with a knife or mandolin.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestysouthindiankitchen.com/spicy-baked-zucchini-chips/#wprm-recipe-16521-step-0-2".into(),
                        ],
                        name: vec![
                            "In a large bowl add zucchini, combine the oil, salt, pepper, cumin powder, and cayenne pepper. Stir to combine.".into(),
                        ],
                        text: vec![
                            "In a large bowl add zucchini, combine the oil, salt, pepper, cumin powder, and cayenne pepper. Stir to combine.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestysouthindiankitchen.com/spicy-baked-zucchini-chips/#wprm-recipe-16521-step-0-3".into(),
                        ],
                        name: vec![
                            "Toss well so that each slice is coated with the seasoned oil.".into(),
                        ],
                        text: vec![
                            "Toss well so that each slice is coated with the seasoned oil.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestysouthindiankitchen.com/spicy-baked-zucchini-chips/#wprm-recipe-16521-step-0-4".into(),
                        ],
                        name: vec![
                            "Place the zucchini slices on the prepared baking sheets.".into(),
                        ],
                        text: vec![
                            "Place the zucchini slices on the prepared baking sheets.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestysouthindiankitchen.com/spicy-baked-zucchini-chips/#wprm-recipe-16521-step-0-5".into(),
                        ],
                        name: vec![
                            "Bake for 20 minutes watching very closely. When the zucchini starts to show some brown spots remove from the oven and set aside.".into(),
                        ],
                        text: vec![
                            "Bake for 20 minutes watching very closely. When the zucchini starts to show some brown spots remove from the oven and set aside.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestysouthindiankitchen.com/spicy-baked-zucchini-chips/#wprm-recipe-16521-step-0-6".into(),
                        ],
                        name: vec![
                            "Reduce the oven temperature to 180-200 degrees. Return the zucchini to the oven and cook for an additional 20 minutes or until the slices are crispy.".into(),
                        ],
                        text: vec![
                            "Reduce the oven temperature to 180-200 degrees. Return the zucchini to the oven and cook for an additional 20 minutes or until the slices are crispy.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zestysouthindiankitchen.com/spicy-baked-zucchini-chips/#wprm-recipe-16521-step-0-7".into(),
                        ],
                        name: vec![
                            "Remove from the oven and cool and enjoy".into(),
                        ],
                        text: vec![
                            "Remove from the oven and cool and enjoy".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
            ],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 zucchini washed and dried".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "2 tbsp. olive oil".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "Scant 1/2 tsp salt".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1/2 tsp. black pepper".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1/4 tsp cumin powder".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "¼ tsp cayenne pepper".into(),
                ),
            ],
            recipe_yield: vec![
                RecipeRecipeYieldFieldEnum::Text("4".into()),
            ],
            review: vec![
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "These baked zucchini chips were a great way to enjoy fresh zucchini. So good!".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published:vec!["2026-08-04".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("Jo")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "These spicy baked zucchini chips are crispy, flavorful, and perfectly snackable. A lighter, tasty option with just the right kick!".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published:vec!["2026-07-31".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("Laikyn")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "This worked exactly as written, thanks!".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published:vec!["2026-07-31".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("Linda")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "We've been making these with fresh zucchini from our garden. They cook up super crisp!".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published:vec!["2026-07-30".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("Cecilia")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "Tried these and they were so crispy and flavorful! Loved the cayenne kick!".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published:vec!["2025-02-14".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("Juyali")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "These are insane. I'm obsessed. I love zucchini chips!".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published:vec!["2020-09-06".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("Maren")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "I love the level of spice on these zucchini chips! So good".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published:vec!["2020-09-06".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("Capri")],
                   ..Default::default()
                },
               Review {
                   r#type: AtType::Review.to_opt(),
                   review_body: vec![
                       "These are great, a nice change from the cheese crusted version I usually do. Love the cumin.".into(),
                   ],
                   review_rating: vec![
                       Rating {
                           r#type: AtType::Rating.to_opt(),
                           rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                           ..Default::default()
                       },
                   ],
                   date_published: vec!["2020-09-06".into()],
                   author: vec![RecipeAuthorFieldEnum::new_org("Amanda Marie Boyle")],
                   ..Default::default()
               },
               Review {
                   r#type: AtType::Review.to_opt(),
                   review_body: vec![
                       "Perfect, healthy chip recipe!".into(),
                   ],
                   review_rating: vec![
                       Rating {
                           r#type: AtType::Rating.to_opt(),
                           rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                           ..Default::default()
                       },
                   ],
                   date_published: vec!["2020-09-05".into()],
                   author: vec![RecipeAuthorFieldEnum::new_org("Leslie")],
                   ..Default::default()
               },
               Review {
                   r#type: AtType::Review.to_opt(),
                   review_body: vec![
                       "These chips are amazing!! Love the spices!".into(),
                   ],
                   review_rating: vec![
                       Rating {
                           r#type: AtType::Rating.to_opt(),
                           rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                           ..Default::default()
                       },
                   ],
                   date_published: vec!["2020-09-04".into()],
                   author: vec![RecipeAuthorFieldEnum::new_org("Emily")],
                   ..Default::default()
               },
               Review {
                   r#type: AtType::Review.to_opt(),
                   review_body: vec![
                       "I love these guilt free chips!".into(),
                   ],
                   review_rating: vec![
                       Rating {
                           r#type: AtType::Rating.to_opt(),
                           rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                           ..Default::default()
                       },
                   ],
                   date_published: vec!["2020-09-04".into()],
                   author: vec![RecipeAuthorFieldEnum::new_org("Sue")],
                   ..Default::default()
               },
               Review {
                   r#type: AtType::Review.to_opt(),
                   review_body: vec![
                       "My friends raved about the apricot.".into(),
                   ],
                   review_rating: vec![
                       Rating {
                           r#type: AtType::Rating.to_opt(),
                           rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                           ..Default::default()
                       },
                   ],
                   date_published: vec!["2020-09-04".into()],
                   author: vec![RecipeAuthorFieldEnum::new_org("Laura")],
                   ..Default::default()
               },
               Review {
                   r#type: AtType::Review.to_opt(),
                   review_body: vec![
                       "Spicy and addictive!".into(),
                   ],
                   review_rating: vec![
                       Rating {
                           r#type: AtType::Rating.to_opt(),
                           rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                           ..Default::default()
                       },
                   ],
                   date_published: vec!["2020-09-04".into()],
                   author: vec![RecipeAuthorFieldEnum::new_org("Debra")],
                   ..Default::default()
               },
               Review {
                   r#type: AtType::Review.to_opt(),
                   review_body: vec![
                       "These make for such a delicious snack - we love zucchini!".into(),
                   ],
                   review_rating: vec![
                       Rating {
                           r#type: AtType::Rating.to_opt(),
                           rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                           ..Default::default()
                       },
                   ],
                   date_published: vec!["2020-09-04".into()],
                   author: vec![RecipeAuthorFieldEnum::new_org("Alexandra")],
                   ..Default::default()
               },
               Review {
                   r#type: AtType::Review.to_opt(),
                   review_body: vec![
                       "What a great and healthy snack idea! Pinning for sure!".into(),
                   ],
                   review_rating: vec![
                       Rating {
                           r#type: AtType::Rating.to_opt(),
                           rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                           ..Default::default()
                       },
                   ],
                   date_published: vec!["2020-09-03".into()],
                   author: vec![RecipeAuthorFieldEnum::new_org("Taleen | Just As Tasty")],
                   ..Default::default()
               },
               Review {
                   r#type: AtType::Review.to_opt(),
                   review_body: vec![
                       "These are so delicious and a perfect recipe for using up a glut of zucchini!".into(),
                   ],
                   review_rating: vec![
                       Rating {
                           r#type: AtType::Rating.to_opt(),
                           rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                           ..Default::default()
                       },
                   ],
                   date_published: vec!["2020-09-03".into()],
                   author: vec![RecipeAuthorFieldEnum::new_org("Robyn")],
                   ..Default::default()
               },
               Review {
                   r#type: AtType::Review.to_opt(),
                   review_body: vec![
                       "These are one of our favorite snacks! They don't last long in our house!".into(),
                   ],
                   review_rating: vec![
                       Rating {
                           r#type: AtType::Rating.to_opt(),
                           rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                           ..Default::default()
                       },
                   ],
                   date_published: vec!["2020-09-03".into()],
                   author: vec![RecipeAuthorFieldEnum::new_org("kerri")],
                   ..Default::default()
               },
            ],
            total_time: vec![DurationOrText::Text("PT50M".into())],
            url: vec!["https://zestysouthindiankitchen.com/spicy-baked-zucchini-chips/".into()],
            video: vec![
                RecipeVideoFieldEnum::Clip(
                    Clip {
                        r#type:AtType::VideoObject.to_opt(),
                        creator: vec![ClipCreatorFieldEnum::Organization(Organization {
                            r#type: AtType::Organization.to_opt(),
                            url: vec!["https://www.youtube.com/channel/UC7jV0vpmJ-BCxtQvjDOu1Qg".into()],
                            name: vec!["Swathi Iyer/ Zesty South Indian Kitchen".into()],
                            ..Default::default()
                        })],
                        thumbnail_url: vec![
                            "https://i.ytimg.com/vi/Zu-g6I_OQVk/hqdefault.jpg".into(),
                        ],
                        description: vec![
                            RecipeDescriptionFieldEnum::Text(
                                "Delicious simple, spicy baked zucchini chips, wtih just 5 ingredents you can make delicious sidedish . That too in oven without much cleaning dishes. For full recipes with instructions ,\n\n#zucchinirecipes #bakedchips #zucchinichips".into(),
                            ),
                        ],
                        name: vec![
                            "Spicy Zucchini Chips".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
            ],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
