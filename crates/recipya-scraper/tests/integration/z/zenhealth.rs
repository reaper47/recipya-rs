use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
#[allow(clippy::too_many_lines)]
async fn test_zenhealth_ok() -> Result<()> {
    let got = scrape(Website::ZenHealth, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            aggregate_rating: vec![AggregateRating {
                r#type: AtType::AggregateRating.to_opt(),
                rating_value: vec![AggregateRatingRatingValueFieldEnum::Text("5".into())],
                rating_count: vec![8],
                review_count: vec![8],
                ..Default::default()
            }],
            author: vec![RecipeAuthorFieldEnum::Organization(Organization {
                r#type: AtType::Person.to_opt(),
                name: vec!["Ros".into()],
                url: vec!["https://zenhealth.net/about-me/".into()],
                ..Default::default()
            })],
            cook_time: vec![DurationOrText::Text("PT15M".into())],
            description: vec![RecipeDescriptionFieldEnum::Text("Lemongrass tea has a wonderful, lemony, delicious taste. This recipe is so quick and easy. Just add the grass to boiling water and then leave to steep. Serve hot for a soothing drink or cold for a refreshing summer cool down.".into())],
            date_published: vec!["2025-10-22T05:00:00+00:00".into()],
            keywords: vec![RecipeKeywordsFieldEnum::TextOrURL("lemongrass tea".into())],
            image: vec![
                RecipeImageFieldEnum::URL(
                    "https://zenhealth.net/wp-content/uploads/lemongrass-tea-with-stalk.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://zenhealth.net/wp-content/uploads/lemongrass-tea-with-stalk-500x500.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://zenhealth.net/wp-content/uploads/lemongrass-tea-with-stalk-500x375.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://zenhealth.net/wp-content/uploads/lemongrass-tea-with-stalk-480x270.jpg".into(),
                ),
            ],
            prep_time: vec![DurationOrText::Text("PT2M".into())],
            name: vec!["Lemongrass tea".into()],
            recipe_category: vec!["Drinks".into()],
            recipe_cuisine: vec!["Asian".into()],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text(
                    "1 stalk lemongrass ((1 tbsp dried lemongrass))".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text("3 cups water".into()),
                RecipeRecipeIngredientFieldEnum::Text("piece of ginger ((optional))".into()),
                RecipeRecipeIngredientFieldEnum::Text("sweetener of choice ((optional))".into()),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zenhealth.net/lemongrass-tea-recipe/#wprm-recipe-2125-step-0-0".into(),
                        ],
                        name: vec![
                            "Remove the outermost skin of the stalk. Wash the lemongrass. Fold the grass onto itself.".into(),
                        ],
                        text: vec![
                            "Remove the outermost skin of the stalk. Wash the lemongrass. Fold the grass onto itself.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zenhealth.net/lemongrass-tea-recipe/#wprm-recipe-2125-step-0-1".into(),
                        ],
                        name: vec![
                            "Place a small pot on medium heat. Add water and bring to a boil.".into(),
                        ],
                        text: vec![
                            "Place a small pot on medium heat. Add water and bring to a boil.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        image: vec![
                            HowToStepImageFieldEnum::URL(
                                "https://zenhealth.net/wp-content/uploads/lemongrass-tea-ingredients.jpg".into(),
                            ),
                        ],
                        url: vec![
                            "https://zenhealth.net/lemongrass-tea-recipe/#wprm-recipe-2125-step-0-2".into(),
                        ],
                        name: vec![
                            "Add folded lemongrass stalk. Boil for 15 minutes.".into(),
                        ],
                        text: vec![
                            "Add folded lemongrass stalk. Boil for 15 minutes.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        image: vec![
                            HowToStepImageFieldEnum::URL(
                                "https://zenhealth.net/wp-content/uploads/lemongrass-tea-after-boiling.jpg".into(),
                            ),
                        ],
                        url: vec![
                            "https://zenhealth.net/lemongrass-tea-recipe/#wprm-recipe-2125-step-0-3".into(),
                        ],
                        name: vec![
                            "Turn off heat. Steep for 10 minutes.".into(),
                        ],
                        text: vec![
                            "Turn off heat. Steep for 10 minutes.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zenhealth.net/lemongrass-tea-recipe/#wprm-recipe-2125-step-0-4".into(),
                        ],
                        name: vec![
                            "Add your favorite sweetener (optional) and serve hot or chilled.".into(),
                        ],
                        text: vec![
                            "Add your favorite sweetener (optional) and serve hot or chilled.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
            ],
            recipe_yield: vec![RecipeRecipeYieldFieldEnum::Text("2".into())],
            review: vec![
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "just started on this tea. am looking forward to the benefits. thanks for sharing".into(),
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
                    date_published: vec!["2022-12-21".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("Julie Mduduz")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "I heard I should not boil the fresh leaves but soak, stew in a certain boiling temperature. Is this true to reap benefits? And at what temp for how long?".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published: vec!["2021-07-11".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("Linda")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "I have some in my backyard garden and I drink it just about any day and any time! Gosh, that \"lemony\" aroma that fills the entire house from the kitchen to the parlour and rooms is so, so sensational every time I brew a flask of the drink. I usually take mine without sweeteners, or with an occasional dash of ginger and honey.".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published: vec!["2021-03-28".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("Auwal Gene")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "It's really delicious in uganda we enjoy it too".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published: vec!["2020-12-23".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("Ayo Michael Denish")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "We also do not add any sugar to tea; as less as possible is the best for both of us ! Besides, it overpower the beauty of flavors, right ?".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published: vec!["2020-10-07".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("2pots2cook")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "Am so glad I read on the lemon grass health benefits, this is awesome".into(),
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
                    date_published: vec!["2020-08-29".into()],
                    author: vec![
                        RecipeAuthorFieldEnum::Organization(
                            Organization {
                                r#type: AtType::Person.to_opt(),
                                name: vec![
                                    "LASISI MOSHOOD O".into(),
                                ],
                                ..Default::default()
                            },
                        ),
                    ],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "I'm from the Caribbean we call lemongrass \"fever grass\" , it's really delicious with some sugar or honey or even if you add some milk to it .".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published: vec!["2020-08-23".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("Shelisia")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "Made some lemongrass tea this morning. Was delicious, sat on the patio, drank it warm and watched the rain come down.".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published: vec!["2020-07-27".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("Carrie Vigil")],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec!["Wow this is awesome reading!".into()],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published: vec!["2020-05-11".into()],
                    author: vec![RecipeAuthorFieldEnum::new_org("Amanda")],
                    ..Default::default()
                },
            ],
            total_time: vec![DurationOrText::Text("PT27M".into())],
            url: vec!["https://zenhealth.net/lemongrass-tea-recipe/".into()],
            video: vec![
                RecipeVideoFieldEnum::Clip(
                    Clip {
                        r#type: AtType::VideoObject.to_opt(),
                        thumbnail_url: vec![
                            "https://i.ytimg.com/vi/fva7uRGNzj4/hqdefault.jpg".into(),
                        ],
                        description: vec![
                            ClipDescriptionFieldEnum::Text(
                                "Lemongrass tea (also called fevergrass tea) has a wonderful, lemony, delicious taste. This recipe is so quick and easy. Just add the lemongrass to boiling water and 10 to 15 minutes later you are done! Serve hot for a soothing drink or cold for a refreshing summer cool down.\n\nThat's exactly how to make lemongrass tea from fresh leaves.\n\nBenefits of lemongrass tea:\n• It improves blood parameters (like red and white blood cell counts, hemoglobin levels)\n• It is antimicrobial\n\nFind more on my blogs:\n-\n-\n\nFor more tea recipes, check out:\n\nMusic:\n\n#lemongrasstea #lemongrass".into(),
                            ),
                        ],
                        creator: vec![ClipCreatorFieldEnum::Organization(Organization {
                            r#type: AtType::Organization.to_opt(),
                            name: vec!["We Trini Food".into()],
                            url: vec!["https://www.youtube.com/channel/UCV-3tUC7zShtcXoIGnpwq4Q".into()],
                            ..Default::default()
                        })],
                        name: vec![
                            "How to Make Lemongrass Tea from Fresh Leaves".into(),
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
