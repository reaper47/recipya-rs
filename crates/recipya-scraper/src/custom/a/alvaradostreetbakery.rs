use itertools::Itertools;
use scraper::{ElementRef, Html, Selector};
use unicode_normalization::UnicodeNormalization;

use schema_org::{
    Recipe, at_context,
    field::{
        RecipeDescriptionFieldEnum, RecipeImageFieldEnum, RecipeRecipeInstructionsFieldEnum,
        RecipeRecipeYieldFieldEnum,
    },
};

use crate::{
    Result,
    custom::common::{at_type_recipe, extract_attr, extract_ingredients_list},
};

#[allow(clippy::too_many_lines)]
pub fn parse(doc: &Html, url: &str) -> Result<Recipe> {
    let root = &doc.root_element();

    let directions = root
        .select(&Selector::parse("div.recipe__main")?)
        .find(|el| el.text().any(|s| s == "Directions"));

    let p_sel = Selector::parse("p")?;
    let ol_sel = Selector::parse("ol")?;
    let li_sel = Selector::parse("li")?;

    let mut description = directions
        .and_then(|el| {
            let parent = ElementRef::wrap(el.parent()?)?;

            let paragraphs: Vec<_> = parent.select(&p_sel).collect();
            let n = paragraphs.len();

            Some(
                paragraphs
                    .into_iter()
                    .map(|p| {
                        RecipeDescriptionFieldEnum::Text(
                            p.text().collect::<String>().nfc().collect(),
                        )
                    })
                    .take(n.saturating_sub(1))
                    .collect::<Vec<_>>(),
            )
        })
        .unwrap_or_default();

    let recipe_yield = description
        .extract_if(.., |d| match d {
            schema_org::field::FieldEnum23::Text(s) => s.to_lowercase().starts_with("serves:"),
            schema_org::field::FieldEnum23::TextObject(_) => unreachable!(),
        })
        .map(|f| match f {
            schema_org::field::FieldEnum23::Text(s) => {
                RecipeRecipeYieldFieldEnum::new_quantitative_value(
                    s.split_once(':')
                        .unwrap_or_default()
                        .1
                        .trim()
                        .parse()
                        .unwrap_or_default(),
                )
            }
            schema_org::field::FieldEnum23::TextObject(_) => unreachable!(),
        })
        .collect_vec();

    Ok(Recipe {
        r#type: at_type_recipe(),
        context: at_context(),
        description,
        image: extract_attr(root, "meta[property='og:image:secure_url']", "content")?
            .map_or_default(|s| vec![RecipeImageFieldEnum::URL(s.into())]),
        name: extract_attr(root, "meta[property='og:title']", "content")?
            .map_or_default(|s| vec![s.into()]),
        recipe_ingredient: extract_ingredients_list(
            root,
            ".recipe__ingredients li.metafield-single_line_text_field",
        )
        .unwrap_or_default(),
        recipe_instructions: directions
            .and_then(|el| {
                let mut ancestor = el.parent();
                loop {
                    let node = ancestor?;
                    if let Some(el_ref) = ElementRef::wrap(node)
                        && let Some(ol) = el_ref.select(&ol_sel).next()
                    {
                        return Some(ol);
                    }
                    ancestor = node.parent();
                }
            })
            .map_or_default(|ol| {
                ol.select(&li_sel)
                    .map(|li| {
                        RecipeRecipeInstructionsFieldEnum::Text(li.text().collect::<String>())
                    })
                    .collect::<Vec<_>>()
            }),
        recipe_yield,
        url: vec![url.to_string()],
        ..Default::default()
    })
}
