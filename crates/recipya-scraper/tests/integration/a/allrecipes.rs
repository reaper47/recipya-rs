use crate::prelude::*;

#[tokio::test]
#[ignore = "needs manual testing"]
#[allow(clippy::too_many_lines)]
async fn test_allrecipes_ok() -> Result<()> {
    let got = scrape(Website::AllRecipes, 0).await?;

    let want = Recipe {
        context: at_context(),
        r#type: AtType::Recipe.to_opt(),
        aggregate_rating: vec![
            AggregateRating {
                r#type: AtType::AggregateRating.to_opt(),
                rating_count: vec![19367],
                rating_value: vec![AggregateRatingRatingValueFieldEnum::Text("4.6".into())],
                ..Default::default()
            },
        ],
        author: vec![RecipeAuthorFieldEnum::new_org("Dora")],
        cook_time: vec![DurationOrText::Text("PT10M".into())],
        date_modified: vec!["2026-10-05T05:42:35-04:00".into()],
        date_published: vec!["1998-04-18T16:10:32-04:00".into()],
        description: vec![RecipeDescriptionFieldEnum::Text("This classic chocolate chip cookie recipe makes deliciously buttery cookies with crisp edges, chewy middles, and gooey chocolate chips in every bite.".into())],
        headline: vec!["Best Chocolate Chip Cookies".into()],
        image: vec![
            RecipeImageFieldEnum::ImageObject(ImageObject {
                r#type: AtType::ImageObject.to_opt(),
                width: vec![ImageObjectWidthFieldEnum::Integer(1500)],
                height: vec![ImageObjectHeightFieldEnum::Integer(1125)],
                content_url: vec![
                    "https://www.allrecipes.com/thmb/8xwaWAHtl_QLij6D-G0Z4B1HDVA=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-146-4x3-b108aceffa6043a1ac81c3c5a9b034c8.jpg".into(),
                ],
                credit_text: vec![
                    "Dotdash Meredith Food Studio".into(),
                ],
                url: vec![
                    "https://www.allrecipes.com/thmb/8xwaWAHtl_QLij6D-G0Z4B1HDVA=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-146-4x3-b108aceffa6043a1ac81c3c5a9b034c8.jpg".into(),
                ],
                ..Default::default()
            }.into()),
        ],
        keywords: vec![RecipeKeywordsFieldEnum::TextOrURL("publisher-tested".into())],
        nutrition: vec![NutritionInformation {
            calories: vec![Energy::new("146 kcal")],
            carbohydrate_content: vec![Mass::new("19 g")],
            cholesterol_content: vec![Mass::new("10 mg")],
            context: None,
            fat_content: vec![Mass::new("8 g")],
            fiber_content: vec![Mass::new("1 g")],
            protein_content: vec![Mass::new("2 g")],
            saturated_fat_content: vec![Mass::new("4 g")],
            serving_size: vec![],
            sodium_content: vec![Mass::new("76 mg")],
            sugar_content: vec![],
            r#type: AtType::NutritionInformation.to_opt(),
            trans_fat_content: vec![],
            unsaturated_fat_content: vec![Mass::new("0 g")],
        }],
        name: vec!["Best Chocolate Chip Cookies".into()],
        prep_time: vec![DurationOrText::Text("PT20M".into())],
        publisher: vec![
            RecipePublisherFieldEnum::Organization(
                Organization {
                    r#type: AtType::Organization.to_opt(),
                    logo: vec![
                        OrganizationLogoFieldEnum::ImageObject(
                            ImageObject {
                                r#type: AtType::ImageObject.to_opt(),
                                width: vec![ImageObjectWidthFieldEnum::Integer(112)],
                                height: vec![ImageObjectHeightFieldEnum::Integer(112)],
                                content_url: vec![
                                    "https://www.allrecipes.com/thmb/Z9lwz1y0B5aX-cemPiTgpn5YB0k=/112x112/filters:no_upscale():max_bytes(150000):strip_icc()/allrecipes_logo_schema-867c69d2999b439a9eba923a445ccfe3.png".into(),
                                ],
                                credit_text: vec![
                                    "Allrecipes".into(),
                                ],
                                ..Default::default()
                            }.into(),
                        ),
                    ],
                    same_as: vec![
                        "https://www.facebook.com/allrecipes".into(),
                        "https://www.instagram.com/allrecipes/".into(),
                        "https://www.pinterest.com/allrecipes/".into(),
                        "https://www.tiktok.com/@allrecipes".into(),
                        "https://www.youtube.com/allrecipes".into(),
                        "https://profile.google.com/@allrecipes".into(),
                        "https://flipboard.com/@Allrecipes".into(),
                        "https://en.wikipedia.org/wiki/Allrecipes.com".into(),
                        "http://linkedin.com/company/allrecipes.com".into(),
                        "https://www.threads.com/@allrecipes".into(),
                        "https://x.com/allrecipes".into(),
                    ],
                    url: vec![
                        "https://www.allrecipes.com".into(),
                    ],
                    name: vec![
                        "Allrecipes".into(),
                    ],
                    ..Default::default()
                },
            ),
        ],
        total_time: vec![DurationOrText::Text("PT30M".into())],
        recipe_yield: vec![
            RecipeRecipeYieldFieldEnum::Text("48".into()),
            RecipeRecipeYieldFieldEnum::Text("4 dozen cookies".into()),

        ],
        recipe_category: vec!["Dessert".into()],
        recipe_cuisine: vec!["American".into()],
        recipe_ingredient: vec![
            RecipeRecipeIngredientFieldEnum::Text(
                "1 cup butter, softened".into(),
            ),
            RecipeRecipeIngredientFieldEnum::Text(
                "1 cup white sugar".into(),
            ),
            RecipeRecipeIngredientFieldEnum::Text(
                "1 cup packed brown sugar".into(),
            ),
            RecipeRecipeIngredientFieldEnum::Text(
                "2 eggs".into(),
            ),
            RecipeRecipeIngredientFieldEnum::Text(
                "2 teaspoons vanilla extract".into(),
            ),
            RecipeRecipeIngredientFieldEnum::Text(
                "1 teaspoon baking soda".into(),
            ),
            RecipeRecipeIngredientFieldEnum::Text(
                "2 teaspoons hot water".into(),
            ),
            RecipeRecipeIngredientFieldEnum::Text(
                "0.5 teaspoon salt".into(),
            ),
            RecipeRecipeIngredientFieldEnum::Text(
                "3 cups all-purpose flour".into(),
            ),
            RecipeRecipeIngredientFieldEnum::Text(
                "2 cups semisweet chocolate chips".into(),
            ),
            RecipeRecipeIngredientFieldEnum::Text(
                "1 cup chopped walnuts".into(),
            ),
        ],
        recipe_instructions: vec![
            RecipeRecipeInstructionsFieldEnum::HowToStep(
                HowToStep {
                    r#type: AtType::HowToStep.to_opt(),
                    image: vec![
                        RecipeImageFieldEnum::ImageObject(
                            ImageObject {
                                r#type: AtType::ImageObject.to_opt(),
                                content_url: vec![
                                    "https://www.allrecipes.com/thmb/ikAh8YlzsTfWmVA6G6MRHlq7xtU=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-ddmfs-3188-4x3-step-01-61fd6c03b33f40e0a8bd756cb56ecac1.jpg".into(),
                                ],
                                credit_text: vec![
                                    "Dotdash Meredith Food Studios".into(),
                                ],
                                url: vec![
                                    "https://www.allrecipes.com/thmb/ikAh8YlzsTfWmVA6G6MRHlq7xtU=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-ddmfs-3188-4x3-step-01-61fd6c03b33f40e0a8bd756cb56ecac1.jpg".into(),
                                ],
                                ..Default::default()
                            }.into(),
                        ),
                    ],
                    text: vec![
                        "Gather your ingredients, making sure your butter is softened, and your eggs are room temperature.".into(),
                    ],
                    ..Default::default()
                }.into(),
            ),
            RecipeRecipeInstructionsFieldEnum::HowToStep(
                HowToStep {
                    r#type: AtType::HowToStep.to_opt(),
                    image: vec![
                        RecipeImageFieldEnum::ImageObject(
                            ImageObject {
                                r#type: AtType::ImageObject.to_opt(),
                                content_url: vec![
                                    "https://www.allrecipes.com/thmb/HZVO7UCA4f6YjwRUxMm2bo5Wz2U=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-step-2-1191-1b57f642a52849ce84a25c48363c4013.jpg".into(),
                                ],
                                credit_text: vec![
                                    "Dotdash Meredith Food Studios".into(),
                                ],
                                url: vec![
                                    "https://www.allrecipes.com/thmb/HZVO7UCA4f6YjwRUxMm2bo5Wz2U=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-step-2-1191-1b57f642a52849ce84a25c48363c4013.jpg".into(),
                                ],
                                ..Default::default()
                            }.into(),
                        ),
                    ],
                    text: vec![
                        "Preheat the oven to 350 degrees F (175 degrees C). Beat butter, white sugar, and brown sugar together in a large bowl with an electric mixer until light and creamy, about 4 minutes.".into(),
                    ],
                    ..Default::default()
                }.into(),
            ),
            RecipeRecipeInstructionsFieldEnum::HowToStep(
                HowToStep {
                    r#type: AtType::HowToStep.to_opt(),
                    image: vec![
                        RecipeImageFieldEnum::ImageObject(
                            ImageObject {
                                r#type: AtType::ImageObject.to_opt(),
                                content_url: vec![
                                    "https://www.allrecipes.com/thmb/vb_CS6Q-CEf0cZySd5HgkUV-T_Y=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-step-3-121-f73dc5abc3454dfab534d8efc0e966e6.jpg".into(),
                                ],
                                credit_text: vec![
                                    "Dotdash Meredith Food Studios".into(),
                                ],
                                url: vec![
                                    "https://www.allrecipes.com/thmb/vb_CS6Q-CEf0cZySd5HgkUV-T_Y=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-step-3-121-f73dc5abc3454dfab534d8efc0e966e6.jpg".into(),
                                ],
                                ..Default::default()
                            }.into(),
                        ),
                    ],
                    text: vec![
                        "Beat in eggs, one at a time, then stir in vanilla.".into(),
                    ],
                    ..Default::default()
                }.into(),
            ),
            RecipeRecipeInstructionsFieldEnum::HowToStep(
                HowToStep {
                    r#type: AtType::HowToStep.to_opt(),
                    image: vec![
                        RecipeImageFieldEnum::ImageObject(
                            ImageObject {
                                r#type: AtType::ImageObject.to_opt(),
                                content_url: vec![
                                    "https://www.allrecipes.com/thmb/EHPMpRCIHiCbzy9a3hGDZn0Tgyc=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-step-4-123-abd5290df87f47668cbc8eef6587c292.jpg".into(),
                                ],
                                credit_text: vec![
                                    "Dotdash Meredith Food Studios".into(),
                                ],
                                url: vec![
                                    "https://www.allrecipes.com/thmb/EHPMpRCIHiCbzy9a3hGDZn0Tgyc=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-step-4-123-abd5290df87f47668cbc8eef6587c292.jpg".into(),
                                ],
                                ..Default::default()
                            }.into(),
                        ),
                    ],
                    text: vec![
                        "Dissolve baking soda in hot water; add to batter along with salt and mix until combined.".into(),
                    ],
                    ..Default::default()
                }.into(),
            ),
            RecipeRecipeInstructionsFieldEnum::HowToStep(
                HowToStep {
                    r#type: AtType::HowToStep.to_opt(),
                    image: vec![
                        RecipeImageFieldEnum::ImageObject(
                            ImageObject {
                                r#type: AtType::ImageObject.to_opt(),
                                content_url: vec![
                                    "https://www.allrecipes.com/thmb/4cwC_GLPXQVWlqI2KH0GUbC1-V4=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-step-5-125-b755dee648e949129ad022d8b019b405.jpg".into(),
                                ],
                                credit_text: vec![
                                    "Dotdash Meredith Food Studios".into(),
                                ],
                                url: vec![
                                    "https://www.allrecipes.com/thmb/4cwC_GLPXQVWlqI2KH0GUbC1-V4=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-step-5-125-b755dee648e949129ad022d8b019b405.jpg".into(),
                                ],
                                ..Default::default()
                            }.into(),
                        ),
                    ],
                    text: vec![
                        "Stir in flour just until no dry streaks remain. Fold in chocolate chips and walnuts, if using, until evenly distributed.".into(),
                    ],
                    ..Default::default()
                }.into(),
            ),
            RecipeRecipeInstructionsFieldEnum::HowToStep(
                HowToStep {
                    r#type: AtType::HowToStep.to_opt(),
                    image: vec![
                        RecipeImageFieldEnum::ImageObject(
                            ImageObject {
                                r#type: AtType::ImageObject.to_opt(),
                                content_url: vec![
                                    "https://www.allrecipes.com/thmb/A63M4EgkpKCDtqT1qWgMciQ3-hI=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-step-6-128-44e1d4355a6a4441a3ba993e2a2b74fa.jpg".into(),
                                ],
                                credit_text: vec![
                                    "Dotdash Meredith Food Studios".into(),
                                ],
                                url: vec![
                                    "https://www.allrecipes.com/thmb/A63M4EgkpKCDtqT1qWgMciQ3-hI=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-step-6-128-44e1d4355a6a4441a3ba993e2a2b74fa.jpg".into(),
                                ],
                                ..Default::default()
                            }.into(),
                        ),
                    ],
                    text: vec![
                        "Drop rounded 1 ½-tablespoon portions of dough 2 inches apart onto ungreased baking sheets, using a medium cookie scoop if desired.".into(),
                    ],
                    ..Default::default()
                }.into(),
            ),
            RecipeRecipeInstructionsFieldEnum::HowToStep(
                HowToStep {
                    r#type: AtType::HowToStep.to_opt(),
                    image: vec![
                        RecipeImageFieldEnum::ImageObject(
                            ImageObject {
                                r#type: AtType::ImageObject.to_opt(),
                                content_url: vec![
                                    "https://www.allrecipes.com/thmb/NFy1pucQzBWKkvRGRvcQgFcmu9E=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-step-7-134-e0952f5171a2434dbb2b3bb53b18648a.jpg".into(),
                                ],
                                credit_text: vec![
                                    "Dotdash Meredith Food Studios".into(),
                                ],
                                url: vec![
                                    "https://www.allrecipes.com/thmb/NFy1pucQzBWKkvRGRvcQgFcmu9E=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-step-7-134-e0952f5171a2434dbb2b3bb53b18648a.jpg".into(),
                                ],
                                ..Default::default()
                            }.into(),
                        ),
                    ],
                    text: vec![
                        "Bake in the preheated oven until the edges are lightly browned and the centers are just set, about 10 minutes.".into(),
                    ],
                    ..Default::default()
                }.into(),
            ),
            RecipeRecipeInstructionsFieldEnum::HowToStep(
                HowToStep {
                    r#type: AtType::HowToStep.to_opt(),
                    image: vec![
                        RecipeImageFieldEnum::ImageObject(
                            ImageObject {
                                r#type: AtType::ImageObject.to_opt(),
                                content_url: vec![
                                    "https://www.allrecipes.com/thmb/5tMxJUaTaqQNYD3O-56aG4L9t00=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-step-8-138-d4f25b55db5c417b9d6ece8cf98700f3.jpg".into(),
                                ],
                                credit_text: vec![
                                    "Dotdash Meredith Food Studios".into(),
                                ],
                                url: vec![
                                    "https://www.allrecipes.com/thmb/5tMxJUaTaqQNYD3O-56aG4L9t00=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-step-8-138-d4f25b55db5c417b9d6ece8cf98700f3.jpg".into(),
                                ],
                                ..Default::default()
                            }.into(),
                        ),
                    ],
                    text: vec![
                        "Let the cookies cool briefly on the baking sheets, then transfer them to a wire rack to cool completely.".into(),
                    ],
                    ..Default::default()
                }.into(),
            ),
            RecipeRecipeInstructionsFieldEnum::HowToStep(
                HowToStep {
                    r#type: AtType::HowToStep.to_opt(),
                    image: vec![
                        RecipeImageFieldEnum::ImageObject(
                            ImageObject {
                                r#type: AtType::ImageObject.to_opt(),
                                content_url: vec![
                                    "https://www.allrecipes.com/thmb/8xwaWAHtl_QLij6D-G0Z4B1HDVA=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-146-4x3-b108aceffa6043a1ac81c3c5a9b034c8.jpg".into(),
                                ],
                                credit_text: vec![
                                    "Dotdash Meredith Food Studio".into(),
                                ],
                                url: vec![
                                    "https://www.allrecipes.com/thmb/8xwaWAHtl_QLij6D-G0Z4B1HDVA=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/10813-best-chocolate-chip-cookies-mfs-146-4x3-b108aceffa6043a1ac81c3c5a9b034c8.jpg".into(),
                                ],
                                ..Default::default()
                            }.into(),
                        ),
                    ],
                    text: vec![
                        "Serve or store cooled cookies in an airtight container.".into(),
                    ],
                    ..Default::default()
                }.into(),
            ),
        ],
        review: vec![
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "vERRY eXXCELLENT cOOOKIE! I worked 10 years as a baker and the recipe we used at the bake shop was similar except this recipe didn't call for any cream of tartar, so I added it to my version. I added 1/2 tspn. What it does is make the cookie crack better when baking which gives it a better appeal in appearance as appose to that smooth top looking cookie which I don't like. It doesn't do anything for flavor so if you don't care about whether its smooth or cracked then don't bother with the suggestion.".into(),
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
                author: vec![ReviewAuthorFieldEnum::new_org("Chuck Sampson")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "I've tried a lot of different chocolate chip cookie recipes and this is the best one by far! The only change I've made is to the sugar amounts: 1/2 cup white sugar and 1 1/2 cups brown sugar-I think it makes them chewier. I omit the nuts and in my oven they take about 12 minutes to bake. So yummy!!".into(),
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
                    "2005-11-17T15:41:13.467Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("Jen Gerbrandt")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "These chocolate chip cookies were very, very good. I have been trying chocolate chip cookie recipes forever to find the perfect cookie and this one is very close. They weren't too cake-like and they weren't thin and greasy, they were the perfect in-between cookie. That said, the dough is very thick once you mix all the ingredients together. A bit of advice - if you like a thinner cookie and not so cake-like, make a smaller ball of dough and when you place it on the cookie sheet be sure to flatten it quite a bit as the dough doesn't seem to spread when in the oven. If you like thick cookies, just leave them in the ball and they'll stay big. As the recipe states, they are crisp on the outside and chewy on the inside - still nice and moist the following day. I added some Skor toffee bits to the recipe and they turned out amazing - will definitely make again!! Thanks for sharing.".into(),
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
                    "2006-01-05T06:43:10.670Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("SPORTSNUT")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "Superb. I give 4 1/2 stars to the original recipe since it calls for 50/50 white &amp;amp; brown sugar. Since then, I've used ALL brown sugar and increased the salt to 2/3 teaspoons, and it was PERFECT. The flavor was a lot richer. I've tried 4 recipes from this site and I'm glad I finally found my Master recipe. Some of the other recipes on this site calls for pudding mix in the batter - which baffles me. This is an excellent cookie (soft and chewy) that has only good old-fashioned ingredients. Most importantly, it stays chewy, not hard. Look no further folks, this is the one. (For walnut sized dough balls, and I did roll them for a more uniform look, 11-12 min. was perfect. 10 min. was still a little doughy). TIP - if your cookies sit around for a few days (if that's possible) and gets a little dry, put a fresh slice of sandwich bread in the same container as the cookies and they will moisten right up.".into(),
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
                    "2008-02-05T15:28:09.803Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("MommyFromSeattle")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "Perfect Chocolate Chip recipe. I did not use hot water or nuts and I rolled into two logs and wrapped in plastic wrap. Put both in large freezer bag and sliced and baked off when needed. I baked at 350 for 13 minutes (frozen).".into(),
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
                    "2022-01-06T22:53:07.457Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("cxgc5b24fd")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "This cookie was amazing! They baked perfectly in my oven at 325 for 12 minutes. I followed a couple suggestions of reducing white sugar to 1/2 C and increasing brown sugar to 1 1/2 C as well as adding 1 C of white chocolate chips. Instead of walnuts I added roasted pecan pieces to mine. My husband took one bite and said \"you're a goddess\" haha This will be my go-to cookie recipe".into(),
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
                    "2018-08-24T15:16:41.833Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("Amy Mendivil")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "I did as another rater suggested: skipped dissolving baking soda in water and increased the vanilla to 1 tablespoon, and changed the sugar to 1/2 cup white and 1.5 cups brown. Baked for 12 minutes at 350 and OMG they taste like they came from a bakery! I have never made better cookies.\n\nI do not own a mixer and therefore make everything by hand, so this recipe seemed daunting at first... but with a little elbow grease, it was a snap.".into(),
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
                    "2012-05-31T23:06:14.880Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("angelmuffin")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "These are awesome cookies. I followed the advice of others by making the following tweaks: (1) I used a half cup of sugar and one-and-a-half cups of brown sugar; (2) I omitted the water; (3) I added a teaspoon of cream of tartar to the batter; (4) I refrigerated the batter for at least an hour before scooping and baking. The cookies retained their shape and didn't spread when baked. I think the cream of tartar made a difference, and the cookies did not come out too cakey either! This recipe is going in my \"favorites\" cookbook.".into(),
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
                    "2025-06-21T22:03:07.018Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("litg8r")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "They came out a little more crunchy than I would've liked. I chilled the dough in the fridge for about 10 minutes. I also have a convection oven so I had to do about 14 minutes in the oven to get them to even be slightly brown, let cool on the pan for about 2 minutes before moving to the cooling rack. I used Ghirardelli chocolate chips and had a great flavor with those.".into(),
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
                    "2024-12-08T05:23:59.990Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("Wickedella")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "To make these as Christmas cookies, I used 1 cup plain white sugar and 1 cup of Moreno or pure cane unbleached sugar. I added a few drops peppermint essential oil. Then instead of plain chocolate chips, I used a combination of crushed peppermint candy and chopped up Andes mints. They did take longer to bake than the recipe said, about 15 minutes.".into(),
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
                    "2024-12-05T21:53:04.482Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("Lillian Hughes")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "Best cookies I have ever made. I will say that you should weigh your flour in grams. All-Purpose flours weighs 120 grams per cup. If you sift the flour into a cup you will have the right amount but if you just dip the cup in the flour you will get too much. This will end up making the cookies had and not turn out right. Just over 2 cups resulted the in correct weight in grams I needed for the recipe. No one sifts flour anymore and when you are baking it makes a huge difference. I would suggest trying the recipe again weighing the flour if you did not get good results. Also, blend the butter and sugar thoroughly (room temperature no salt added butter is a must). I will definitely make these again. I made exactly as stated.".into(),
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
                    "2024-09-16T15:57:50.614Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("Amy Gates")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "Easy to make and very good. Thank you for sharing!".into(),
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
                    "2026-12-25T07:45:28.472Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("MyRecipes Member")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "Kids gave these a 10 out of 10".into(),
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
                    "2026-12-25T02:57:38.678Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("amandaochs")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "I don’t know why I’m my sleepy first thing state I actually used the indicated baking soda in the recipe instead of baking powder since you need an acid to activate the leavener. Weak, bros.".into(),
                ],
                review_rating: vec![
                    Rating {
                        r#type: AtType::Rating.to_opt(),
                        rating_value: vec![
                            RatingRatingValueFieldEnum::Text("1".into()),
                        ],
                        ..Default::default()
                    },
                ],
                date_published: vec![
                    "2026-12-24T18:52:25.252Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("MyRecipes Member")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "Loved the cookies. Perfect mix of chewy center with crispy outer. I used all organic ingredients and Kerry gold butter for a cookie that was better than anything".into(),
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
                    "2026-12-24T18:12:18.161Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("Zzzyp")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "These are excellent cookies. Used tips and reviews to modify the original recipe: no hot water, 1/2 tsp. cream of tartar. Mixed 3 types of Ghirardelli chips, rolled in to balls and slightly flattened. My oven worked best at 350 convection for 8-10 minutes. Thank you to submitter and all the relevant reviews!".into(),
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
                    "2026-12-24T12:45:03.522Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("NH Grammy")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "A perfect chocolate chip christmas cookie.".into(),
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
                    "2026-12-23T19:48:30.690Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("MyRecipes Member")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "i didn't have brown sugar so I used maole syrup and it turned out fine. It kinda come into a blob, but was still good. Hope my dad will like them!!".into(),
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
                    "2026-12-21T14:32:33.121Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("Cadence")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "I made these Best Chocolate Chip Cookies and they turned out absolutely perfect — crisp edges with chewy centers, exactly as the recipe description promises. I chilled the dough for 30 minutes as a tip suggested, which helped them hold their shape beautifully in the oven. Simple ingredients, consistent results, and my whole family loved them. This is now my go-to chocolate chip cookie recipe and I will be making this again and again!".into(),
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
                    "2026-12-18T13:37:40.937Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("MyRecipes Member")],
                ..Default::default()
            },
            Review {
                r#type: AtType::Review.to_opt(),
                review_body: vec![
                    "I recently tried this Best Chocolate Chip Cookies recipe and it was absolutely wonderful -- the cookies turned out perfectly crisp on the edges and soft and chewy in the middle, with plenty of melty chocolate chips in every bite. The batch makes a generous 4 dozen, which was great for sharing with family, and the ingredients are simple pantry staples. My whole kitchen smelled amazing while they baked, and even my picky eaters cleaned their plates. I followed the recipe exactly as written and got consistent results. This is now my go-to chocolate chip cookie recipe and I can see why it has nearly 15,000 reviews -- it truly is the best. Highly recommend for anyone who loves classic, homemade cookies!".into(),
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
                    "2026-12-17T14:23:06.618Z".into(),
                ],
                author: vec![ReviewAuthorFieldEnum::new_org("MyRecipes Member")],
                ..Default::default()
            },
        ],
        url: vec![
            "https://www.allrecipes.com/recipe/10813/best-chocolate-chip-cookies/".into(),
        ],
        video: vec![
            RecipeVideoFieldEnum::Clip(
                Clip {
                    r#type: AtType::VideoObject.to_opt(),
                    thumbnail_url: vec![
                        "https://cdn.jwplayer.com/v2/media/qHQSNVCK/thumbnails/tibAvzY8.jpg?width=1280".into(),
                    ],
                    description: vec![
                        ClipDescriptionFieldEnum::Text(
                            "When it comes to fresh and delicious cookies, nothing beats homemade. In this video, Nicole shows you how to make Allrecipes’s top rated recipe for chocolate chip cookies. Using a deliciously sweet cookie dough that’s beaten with brown sugar and vanilla, fold in mini chocolate chips. Once the dough has been chilled in the fridge, distribute it onto a baking sheet and bake for ten minutes in the oven. With a tender texture and a rich, buttery taste, they're the ultimate comfort snack!".into(),
                        ),
                    ],
                    name:vec! [
                        "How to Make the Best Chocolate Chip Cookies".into(),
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
