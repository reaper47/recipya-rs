use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
#[allow(clippy::too_many_lines)]
async fn test_zardyplants_ok() -> Result<()> {
    let got = scrape(Website::ZardyPlants, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            aggregate_rating: vec![
                AggregateRating {
                    r#type: AtType::AggregateRating.to_opt(),
                    rating_value: vec![
                        AggregateRatingRatingValueFieldEnum::Text("4.9".into()),
                    ],
                    review_count: vec![10],
                    ..Default::default()
                },
            ],
            author: vec![RecipeAuthorFieldEnum::Organization(Organization {
                r#type: AtType::Person.to_opt(),
                name: vec!["Liz Madsen".into()],
                url: vec!["https://zardyplants.com/about/".into()],
                ..Default::default()
            })],
            cooking_method: vec!["Stove top".into()],
            cook_time: vec![DurationOrText::Text("PT20M".into())],
            date_published: vec!["2021-02-11".into()],
            description: vec![RecipeDescriptionFieldEnum::Text(
                "Rich, cozy and PACKED with flavor, this easy Vegan Tom Kha Soup is a Thai-inspired recipe that is simple and quick to make.".into(),
            )],
            image: vec![
                RecipeImageFieldEnum::URL(
                    "https://zardyplants.com/wp-content/uploads/2021/02/Vegan-Tom-Kha-05-rotated-225x225.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://zardyplants.com/wp-content/uploads/2021/02/Vegan-Tom-Kha-05-rotated-260x195.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://zardyplants.com/wp-content/uploads/2021/02/Vegan-Tom-Kha-05-rotated-320x180.jpg".into(),
                ),
                RecipeImageFieldEnum::URL(
                    "https://zardyplants.com/wp-content/uploads/2021/02/Vegan-Tom-Kha-05-rotated.jpg".into(),
                ),
            ],
            keywords: vec![
                RecipeKeywordsFieldEnum::TextOrURL("Vegan, Gluten-Free, Oil-Free, Nut-Free, Can Be Sugar-Free, Vegan Tom Kha".into()),
            ],
            name: vec!["Vegan Tom Kha Soup (Thai Inspired)".into()],
            nutrition: vec![NutritionInformation {
                calories: vec![Energy::new("409 calories")],
                carbohydrate_content: vec![Mass::new("33.4 g")],
                cholesterol_content: vec![Mass::new("0 mg")],
                context: None,
                fat_content: vec![Mass::new("23.8 g")],
                fiber_content: vec![Mass::new("5.7 g")],
                protein_content: vec![Mass::new("18 g")],
                saturated_fat_content: vec![Mass::new("15.2 g")],
                serving_size: vec!["2 cups".into()],
                sodium_content: vec![Mass::new("227.9 mg")],
                sugar_content: vec![Mass::new("13.1 g")],
                r#type: Some("nutritionInformation".into()),
                trans_fat_content: vec![Mass::new("0 g")],
                unsaturated_fat_content: vec![],
            }],
            prep_time: vec![DurationOrText::Text("PT10M".into())],
            recipe_category: vec!["Entree".into()],
            recipe_cuisine: vec!["Thai".into()],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text("1 small white onion, sliced or diced".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 inches (to taste) galangal or ginger, grated".into()),
                RecipeRecipeIngredientFieldEnum::Text("Thai chilies to taste, minced (see note 2) (I used 3)".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 stalk fresh lemongrass if you can find it or 1-2 tbsp lemongrass paste".into()),
                RecipeRecipeIngredientFieldEnum::Text("2-3 tsp Thai red curry paste (to taste)".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 pound shiitake mushrooms, chopped".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 large red bell pepper, halved and thinly sliced".into()),
                RecipeRecipeIngredientFieldEnum::Text("4 cups vegan chicken broth (see note 3), recommend Better Than Bouillon".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 cans coconut milk".into()),
                RecipeRecipeIngredientFieldEnum::Text("2 16-oz blocks extra firm tofu, cut in ½” dice (see note 4)".into()),
                RecipeRecipeIngredientFieldEnum::Text("Juice of 2-ish limes".into()),
                RecipeRecipeIngredientFieldEnum::Text("2-3 tbsp coconut sugar, to taste".into()),
                RecipeRecipeIngredientFieldEnum::Text("Green onions and cilantro to garnish".into()),
                RecipeRecipeIngredientFieldEnum::Text("Kaffir lime leaves if you can find them".into()),
                RecipeRecipeIngredientFieldEnum::Text("3 cloves garlic".into()),
                RecipeRecipeIngredientFieldEnum::Text("8 oz rice vermicelli noodles, optional".into()),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zardyplants.com/recipes/vegan-tom-kha-soup-thai-inspired/#instruction-step-1".into(),
                        ],
                        name: vec![
                            "Prep".into(),
                        ],
                        text: vec![
                            "When making a soup, I like to pre-chop all my vegetables for less stress during cooking time, but that’s just a tip.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zardyplants.com/recipes/vegan-tom-kha-soup-thai-inspired/#instruction-step-2".into(),
                        ],
                        name: vec![
                            "Saute aromatics".into(),
                        ],
                        text: vec![
                            "Add the white onion, grated ginger, minced garlic, fresh lemongrass if you have it, and minced Thai chilies to a large nonstick pot. If you cook with oil you could certainly use that. I just add a little water from a small cup any time something starts to stick. Saute over medium high heat, stirring constantly, for 1-2 minutes until fragrant. Add the Thai red curry paste&nbsp;and, if you couldn’t find fresh lemongrass, the lemongrass paste. Stir constantly for another 1-2 minutes.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zardyplants.com/recipes/vegan-tom-kha-soup-thai-inspired/#instruction-step-3".into(),
                        ],
                        name: vec![
                            "Add mushrooms and bell pepper".into(),
                        ],
                        text: vec![
                            "Now add the chopped mushrooms and red bell pepper, and saute for 5 minutes, stirring frequently and adding a splash of water when needed.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zardyplants.com/recipes/vegan-tom-kha-soup-thai-inspired/#instruction-step-4".into(),
                        ],
                        name: vec![
                            "Add broth".into(),
                        ],
                        text: vec![
                            "Add the vegan chicken broth or vegetable broth and coconut milk, turn the heat down to medium, and bring to a high simmer. Add the cubed tofu and let cook for about 6-8 minutes.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zardyplants.com/recipes/vegan-tom-kha-soup-thai-inspired/#instruction-step-5".into(),
                        ],
                        name: vec![
                            "Make the noodles".into(),
                        ],
                        text: vec![
                            "Meanwhile, if using, soak or cook your rice vermicelli noodles&nbsp;in a different pot.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zardyplants.com/recipes/vegan-tom-kha-soup-thai-inspired/#instruction-step-6".into(),
                        ],
                        name: vec![
                            "Finish up".into(),
                        ],
                        text: vec![
                            "Add the coconut sugar (if using), and juice of 2ish limes (to taste). Let warm for a minute or two, then remove from heat.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zardyplants.com/recipes/vegan-tom-kha-soup-thai-inspired/#instruction-step-7".into(),
                        ],
                        name: vec![
                            "Serve".into(),
                        ],
                        text: vec![
                            "Ladle the soup into bowls and add noodles to each bowl (if using). Garnish with thinly sliced green onions and lots of cilantro (if you like) and a few lime wedges.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://zardyplants.com/recipes/vegan-tom-kha-soup-thai-inspired/#instruction-step-8".into(),
                        ],
                        name: vec![
                            "Store".into(),
                        ],
                        text: vec![
                            "Store leftover soup separately from the noodles. They’ll each keep in the fridge for up to 5 days in airtight containers. The noodles tend to soak up the broth, so I recommend storing separately when you can. This is a GREAT dish to take to work or school though. I often will make it the night before I go to work and take it for lunch the next day. I pack a lime wedge and some cilantro in a reusable stasher bag&nbsp;to add at work.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
            ],
            recipe_yield: vec![
                RecipeRecipeYieldFieldEnum::Text("12".into()),
                RecipeRecipeYieldFieldEnum::Text("12 cups".into()),
            ],
            review: vec![
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec!["Delicious! Full of flavor and perfect for this chilly weather!".into()],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published: vec!["2021-02-14".into()],
                    author: vec![
                        ReviewAuthorFieldEnum::Organization(
                            Organization {
                                r#type: AtType::Person.to_opt(),
                                name: vec!["Mary".into()],
                                ..Default::default()
                            },
                        ),
                    ],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec!["Just had this tonight. Saw fresh lemongrass at the supermarket and thought, game on. Super yummy. I love the pairing of the sweet of the coconut milk and the spicy of the hot pepper— though I ended up using a jalapeño but it worked out pretty well. I ended up adding the rice noodles and it made quite a filling meal. Excited that there is plenty leftover for tomorrow’s lunch!".into()],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![
                                RatingRatingValueFieldEnum::Text("5".into()),
                            ],
                            ..Default::default()
                        },
                    ],
                    date_published: vec!["2021-02-17".into()],
                    author: vec![
                        ReviewAuthorFieldEnum::Organization(
                            Organization {
                                r#type: AtType::Person.to_opt(),
                                name: vec!["Stephanie".into()],
                                ..Default::default()
                            },
                        ),
                    ],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "Really delicious! This was so easy to make and packed with flavor!".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published: vec!["2021-02-21".into()],
                    author: vec![
                        ReviewAuthorFieldEnum::Organization(
                            Organization {
                                r#type: AtType::Person.to_opt(),
                                name: vec!["Erin".into()],
                                ..Default::default()
                            },
                        ),
                    ],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "So delicious! Easy to make and lasted us several meals. Will definitely be repeating this recipe on the regular throughout the colder months.".into(),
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
                    date_published: vec!["2021-03-02".into()],
                    author: vec![
                        ReviewAuthorFieldEnum::Organization(
                            Organization {
                                r#type: AtType::Person.to_opt(),
                                name: vec!["Christina".into()],
                                ..Default::default()
                            },
                        ),
                    ],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "Wow. So great! I was able to buy Kaffir lime leaves and lemon grass on line and it was so worth it. Better than the Tom Kha at my favorite veggie Thai place. My whole family loved it and was amazed.".into(),
                    ],
                    review_rating: vec![
                        Rating {
                            r#type: AtType::Rating.to_opt(),
                            rating_value: vec![RatingRatingValueFieldEnum::Text("5".into())],
                            ..Default::default()
                        },
                    ],
                    date_published: vec!["2021-08-06".into()],
                    author: vec![
                        ReviewAuthorFieldEnum::Organization(
                            Organization {
                                r#type: AtType::Person.to_opt(),
                                name: vec!["Carol Booth".into()],
                                ..Default::default()
                            },
                        ),
                    ],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "Looove this!!!! Also, love the way you write these recipe posts! And pictures are terrific! You are my new favorite vegan chef!".into(),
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
                    date_published: vec!["2022-01-30".into()],
                    author: vec![
                        ReviewAuthorFieldEnum::Organization(
                            Organization {
                                r#type: AtType::Person.to_opt(),
                                name: vec!["Karen Flynn".into()],
                                ..Default::default()
                            },
                        ),
                    ],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "Hey what stage do you add the kaffir leaves?".into(),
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
                    date_published: vec!["2022-06-17".into()],
                    author: vec![
                        ReviewAuthorFieldEnum::Organization(
                            Organization {
                                r#type: AtType::Person.to_opt(),
                                name: vec!["Neo".into()],
                                ..Default::default()
                            },
                        ),
                    ],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "When do you add the lime leaves???".into(),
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
                    date_published: vec!["2025-01-24".into()],
                    author: vec![
                        ReviewAuthorFieldEnum::Organization(
                            Organization {
                                r#type: AtType::Person.to_opt(),
                                name: vec!["Cat".into()],
                                ..Default::default()
                            },
                        ),
                    ],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "This is a really great recipe. So yummy! Thanks!".into(),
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
                    date_published: vec!["2023-02-25".into()],
                    author: vec![
                        ReviewAuthorFieldEnum::Organization(
                            Organization {
                                r#type: AtType::Person.to_opt(),
                                name: vec!["Andrea".into()],
                                ..Default::default()
                            },
                        ),
                    ],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "Well, I made this even less authentic due to having to sub a few key ingredients... (stores are closed today and really wanted to make this)\r\nOnly had dried mushrooms and soy milk, but figured it's worth a try and am so glad that we did. This soup, even with above modifications, is outstanding. \r\nEasy to make, smells divine and tastes even better.\r\n(Make it without the noddles)\r\nYummy!\r\n\r\nThank you for sharing".into(),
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
                    date_published: vec!["2023-12-26".into()],
                    author: vec![
                        ReviewAuthorFieldEnum::Organization(
                            Organization {
                                r#type: AtType::Person.to_opt(),
                                name: vec!["in2insight".into()],
                                ..Default::default()
                            },
                        ),
                    ],
                    ..Default::default()
                },
            ],
            suitable_for_diet: vec![RestrictedDietEnum::VeganDiet],
            total_time: vec![DurationOrText::Text("PT30M".into())],
            url: vec!["https://zardyplants.com/recipes/vegan-tom-kha-soup-thai-inspired/".into()],
            ..Default::default()
        };
    pretty_assertions::assert_eq!(got, want);
    Ok(())
}
