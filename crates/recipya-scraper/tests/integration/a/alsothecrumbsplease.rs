use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
#[allow(clippy::too_many_lines)]
async fn test_alsothecrumbsplease_ok() -> Result<()> {
    let got = scrape(Website::AlsoTheCrumbsPlease, 0).await?;

    let want = Recipe {
            context: at_context(),
            r#type: AtType::Recipe.to_opt(),
            aggregate_rating: vec![
                AggregateRating {
                    r#type: AtType::AggregateRating.to_opt(),
                    review_count: vec![
                        8,
                    ],
                    rating_count: vec![
                        14,
                    ],
                    rating_value: vec![
                        AggregateRatingRatingValueFieldEnum::Text("5".into()),
                    ],
                    ..Default::default()
                },
            ],
            cook_time: vec![DurationOrText::Text("PT40M".into())],
            date_published: vec![
                 "2021-12-06T11:00:00+00:00".into(),
            ],
            description: vec![
                RecipeDescriptionFieldEnum::Text(
                    "These peanut butter brownies are ultra-fudgy and have the most delicious peanut butter filling. Even if you are a novice home baker, you will love how simple and easy this recipe is. All you need are a few basic ingredients to make this chocolaty treat from scratch.".into(),
                ),
            ],
            image: vec![
                RecipeImageFieldEnum::URL(
                    "https://www.alsothecrumbsplease.com/wp-content/uploads/2021/11/Peanut-Butter-Brownies-13.jpg".into(),
                ),
            ],
            keywords: vec![
                RecipeKeywordsFieldEnum::TextOrURL(
                    "chocolate peanut butter brownie recipe, pb brownies, peanut butter brownies, peanut butter filled brownies, peanut butter swirl brownies".into(),
                ),
            ],
            name: vec!["The Best Chocolate Peanut Butter Brownies".into()],
            nutrition: vec![NutritionInformation {
                calories: vec![Energy::new("348 kcal")],
                carbohydrate_content: vec![Mass::new("32 g")],
                cholesterol_content: vec![Mass::new("47 mg")],
                context: None,
                fat_content: vec![Mass::new("23 g")],
                fiber_content: vec![Mass::new("3 g")],
                protein_content: vec![Mass::new("7 g")],
                saturated_fat_content: vec![Mass::new("11 g")],
                serving_size: vec!["1 serving".into()],
                sodium_content: vec![Mass::new("159 mg")],
                sugar_content: vec![Mass::new("23 g")],
                r#type: AtType::NutritionInformation.to_opt(),
                trans_fat_content: vec![Mass::new("1 g")],
                unsaturated_fat_content: vec![Mass::new("11 g")],
            }],
            prep_time: vec![DurationOrText::Text("PT15M".into())],
            recipe_yield: vec![
                RecipeRecipeYieldFieldEnum::Text("16".into()),
                RecipeRecipeYieldFieldEnum::Text("16 servings".into()),
            ],
            recipe_category: vec![
                "Dessert".into(),
            ],
            recipe_cuisine: vec!["American".into()],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text("1 cup creamy peanut butter".into()),
                RecipeRecipeIngredientFieldEnum::Text("1/2 cup powdered sugar, sifted".into()),
                RecipeRecipeIngredientFieldEnum::Text("1/4 cup unsalted butter, melted".into()),
                RecipeRecipeIngredientFieldEnum::Text(
                    "8 oz semi-sweet chocolate bars, roughly chopped".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1/2 cup unsalted butter, cut into a few pieces".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text(
                    "1/4 cup unsweetened cocoa powder, spooned and leveled".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text("2 large eggs".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 cup granulated sugar".into()),
                RecipeRecipeIngredientFieldEnum::Text("1 tsp vanilla extract".into()),
                RecipeRecipeIngredientFieldEnum::Text(
                    "2/3 cup all-purpose flour, spooned and leveled".into(),
                ),
                RecipeRecipeIngredientFieldEnum::Text("1/2 tsp salt".into()),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.alsothecrumbsplease.com/the-best-peanut-butter-brownies-recipe/#wprm-recipe-6353-step-0-0".into(),
                        ],
                        name: vec![
                            "Preheat the oven to 350°F (177°C) and line a 9x9-inch (23x23cm) brownie pan with parchment paper. Set aside.".into(),
                        ],
                        text: vec![
                            "Preheat the oven to 350°F (177°C) and line a 9x9-inch (23x23cm) brownie pan with parchment paper. Set aside.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.alsothecrumbsplease.com/the-best-peanut-butter-brownies-recipe/#wprm-recipe-6353-step-0-1".into(),
                        ],
                        name: vec![
                            "In a large mixing bowl, whisk the peanut butter, powdered sugar, and melted butter until smooth and combined. Set aside.".into(),
                        ],
                        text: vec![
                            "In a large mixing bowl, whisk the peanut butter, powdered sugar, and melted butter until smooth and combined. Set aside.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.alsothecrumbsplease.com/the-best-peanut-butter-brownies-recipe/#wprm-recipe-6353-step-0-2".into(),
                        ],
                        name: vec![
                            "Place the chocolate and butter in a microwave-safe bowl and heat until melted. Stir every 15-20 seconds to prevent the chocolate from overheating and burning. Remove the bowl from the microwave, add the cocoa powder and stir until combined. Let rest for 5 minutes.".into(),
                        ],
                        text: vec![
                            "Place the chocolate and butter in a microwave-safe bowl and heat until melted. Stir every 15-20 seconds to prevent the chocolate from overheating and burning. Remove the bowl from the microwave, add the cocoa powder and stir until combined. Let rest for 5 minutes.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.alsothecrumbsplease.com/the-best-peanut-butter-brownies-recipe/#wprm-recipe-6353-step-0-3".into(),
                        ],
                        name: vec![
                            "In a large mixing bowl, beat the eggs, sugar and vanilla for about 2-3 minutes until frothy. Add the chocolate mixture and whisk to combine. Then add the flour and salt and stir just to combine.".into(),
                        ],
                        text: vec![
                            "In a large mixing bowl, beat the eggs, sugar and vanilla for about 2-3 minutes until frothy. Add the chocolate mixture and whisk to combine. Then add the flour and salt and stir just to combine.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.alsothecrumbsplease.com/the-best-peanut-butter-brownies-recipe/#wprm-recipe-6353-step-0-4".into(),
                        ],
                        name: vec![
                            "You can assemble the brownie batter and peanut butter filling in two ways, filled or swirled. Either pour half of the brownie batter into the pan and cover the bottom, then add the peanut butter filling and top with the remaining brownie batter. Or you can alternate spoon dollops of peanut butter filling and chocolate brownie batter into the pan and draw a swirl.".into(),
                        ],
                        text: vec![
                            "You can assemble the brownie batter and peanut butter filling in two ways, filled or swirled. Either pour half of the brownie batter into the pan and cover the bottom, then add the peanut butter filling and top with the remaining brownie batter. Or you can alternate spoon dollops of peanut butter filling and chocolate brownie batter into the pan and draw a swirl.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.alsothecrumbsplease.com/the-best-peanut-butter-brownies-recipe/#wprm-recipe-6353-step-0-5".into(),
                        ],
                        name: vec![
                            "Bake for 15 minutes. Then, remove the brownies from the oven and let them cool for 10 minutes. Turn the pan around, return to the oven, and bake for another 15-20 minutes, or until a toothpick comes out slightly dirty with a few crumbs attached.".into(),
                        ],
                        text: vec![
                            "Bake for 15 minutes. Then, remove the brownies from the oven and let them cool for 10 minutes. Turn the pan around, return to the oven, and bake for another 15-20 minutes, or until a toothpick comes out slightly dirty with a few crumbs attached.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.alsothecrumbsplease.com/the-best-peanut-butter-brownies-recipe/#wprm-recipe-6353-step-0-6".into(),
                        ],
                        name: vec![
                            "Remove from the oven and let cool in the pan until firm enough to lift them out of the pan without breaking them, about 45-60 minutes. Then transfer to a cooling rack and let cool completely.".into(),
                        ],
                        text: vec![
                            "Remove from the oven and let cool in the pan until firm enough to lift them out of the pan without breaking them, about 45-60 minutes. Then transfer to a cooling rack and let cool completely.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
                RecipeRecipeInstructionsFieldEnum::HowToStep(
                    HowToStep {
                        r#type: AtType::HowToStep.to_opt(),
                        url: vec![
                            "https://www.alsothecrumbsplease.com/the-best-peanut-butter-brownies-recipe/#wprm-recipe-6353-step-0-7".into(),
                        ],
                        name: vec![
                            "Cut into squares and serve. Store leftovers in an airtight container for up to 4 days or freeze for up to 3 months.".into(),
                        ],
                        text: vec![
                            "Cut into squares and serve. Store leftovers in an airtight container for up to 4 days or freeze for up to 3 months.".into(),
                        ],
                        ..Default::default()
                    }.into(),
                ),
            ],
            review: vec![
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "Delicious! I used semi-sweet chocolate chips because that's what I had and brown sugar instead of white. Also used Kirkland creamy peanut butter (only peanuts and water). Followed recipe other than that (including taking them out of the oven for 10 mins) and they turned out perfect. Left them in for a total of 40 mins. Thank you for sharing! Will make again for sure.".into(),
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
                    author: vec![ReviewAuthorFieldEnum::new_org("Viv")],
                    date_published: vec![
                        "2025-06-22".into(),
                    ],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "These are incredible!! My friends seemed unsure of the peanut butter at first but then went back for FOURTHS. These are definitely my new favourite, oh and they're so fudgy in the middle!!".into(),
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
                    author: vec![ReviewAuthorFieldEnum::new_org("Sian")],
                    date_published: vec![
                        "2020-06-08".into(),
                    ],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "Thx fir that revipe. Found it on Pinterest and had to give it a try. I appreciate the leasurement were also in metric (i'm in france). And, most if all, the result is really TASTY ! Will def do it again. Thumbs up !".into(),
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
                    author: vec![ReviewAuthorFieldEnum::new_org("Nou Ga")],
                    date_published: vec![
                        "2019-06-21".into(),
                    ],
                    ..Default::default()
                },
                Review {
                    r#type: AtType::Review.to_opt(),
                    review_body: vec![
                        "These are amazing!do you know if these will keep any longer? I can usually keep brownies for a couple of weeks, although normally baked with melted chocolate in the mix so don't know if this makes a difference?".into(),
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
                    author: vec![ReviewAuthorFieldEnum::new_org("Brinda")],
                    date_published: vec![
                        "2019-06-10".into(),
                    ],
                    ..Default::default()
                },
            ],
            total_time: vec![DurationOrText::Text("PT55M".into())],
            url: vec![
                "https://www.alsothecrumbsplease.com/the-best-peanut-butter-brownies-recipe/"
                    .into(),
            ],
            video: vec![
                RecipeVideoFieldEnum::Clip(
                    Clip {
                        r#type: AtType::VideoObject.to_opt(),
                        thumbnail_url: vec![
                            "https://content.jwplatform.com/thumbs/HGYEZsWh-720.jpg".into(),
                        ],
                        description: vec![
                            ClipDescriptionFieldEnum::Text(
                                "Who doesn't love to sink their teeth into gooey peanut butter brownies? These brownies are ultra-fudgy and have the most delicious peanut butter filling. Even if you are a novice home baker, you will love how simple and easy this recipe is. All you need are a few basic ingredients to make this chocolaty treat from scratch.".into(),
                            ),
                        ],
                        name: vec![
                            "Chocolate Peanut Butter Brownies".into(),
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
