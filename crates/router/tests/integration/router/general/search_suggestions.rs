use models::{Recipe, settings::UserSettingDetails, user::User};
use test_db::default_config;
use test_harness::{AppState, build_server_logged_in};
use test_models::a_complete_recipe_for_create;

use crate::Result;

fn url(term: &str) -> String {
    format!("/search-suggestions?q={term}")
}

#[tokio::test]
async fn test_categories_ok() -> Result<()> {
    let (server, state) = build_server_logged_in(default_config()).await?;
    let _ = insert_basic_recipe(&state).await;

    let res = server.get(&url("cat:")).await;

    res.assert_status_ok();
    pretty_assertions::assert_eq!(
        res.text()
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" "),
        r#"<li><a tabindex="0" _="on click set #search-recipes.value to 'cat:dinner' then add .hidden to #search-suggestions-menu then call #search-recipes.focus() then set #search-recipes.selectionStart to #search-recipes.value.length then set #search-recipes.selectionEnd to #search-recipes.value.length">dinner</a></li>"#
    );
    Ok(())
}

#[tokio::test]
async fn test_cuisines_ok() -> Result<()> {
    let (server, state) = build_server_logged_in(default_config()).await?;
    let _ = insert_basic_recipe(&state).await;
    let (mut recipe, _) = a_complete_recipe_for_create();
    recipe.name = "Test Recipe".into();
    recipe.cuisine = Some("Italian".into());
    let user_id = User::all(&state.mm).await?[0].id;
    let settings = UserSettingDetails::get(&state.mm, user_id).await?;
    let _ = Recipe::create(&state.mm, user_id, &recipe, &settings).await?;

    let res = server.get(&url("cui:")).await;

    res.assert_status_ok();
    pretty_assertions::assert_eq!(
        res.text()
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" "),
        r#"<li><a tabindex="0" _="on click set #search-recipes.value to 'cui:italian' then add .hidden to #search-suggestions-menu then call #search-recipes.focus() then set #search-recipes.selectionStart to #search-recipes.value.length then set #search-recipes.selectionEnd to #search-recipes.value.length">italian</a></li><li><a tabindex="0" _="on click set #search-recipes.value to 'cui:thai' then add .hidden to #search-suggestions-menu then call #search-recipes.focus() then set #search-recipes.selectionStart to #search-recipes.value.length then set #search-recipes.selectionEnd to #search-recipes.value.length">thai</a></li>"#
    );
    Ok(())
}

#[tokio::test]
async fn test_general_ingredients_ok() -> Result<()> {
    let (server, state) = build_server_logged_in(default_config()).await?;
    let _ = insert_basic_recipe(&state).await;

    let res = server.get(&url("ing:")).await;

    res.assert_status_ok();
    pretty_assertions::assert_eq!(
        res.text()
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" "),
        r#"<li><a tabindex="0" _="on click set #search-recipes.value to 'ing:blue spinach' then add .hidden to #search-suggestions-menu then call #search-recipes.focus() then set #search-recipes.selectionStart to #search-recipes.value.length then set #search-recipes.selectionEnd to #search-recipes.value.length">blue spinach</a></li><li><a tabindex="0" _="on click set #search-recipes.value to 'ing:cinnamon' then add .hidden to #search-suggestions-menu then call #search-recipes.focus() then set #search-recipes.selectionStart to #search-recipes.value.length then set #search-recipes.selectionEnd to #search-recipes.value.length">cinnamon</a></li><li><a tabindex="0" _="on click set #search-recipes.value to 'ing:lemon juice' then add .hidden to #search-suggestions-menu then call #search-recipes.focus() then set #search-recipes.selectionStart to #search-recipes.value.length then set #search-recipes.selectionEnd to #search-recipes.value.length">lemon juice</a></li><li><a tabindex="0" _="on click set #search-recipes.value to 'ing:top quality chicken filet' then add .hidden to #search-suggestions-menu then call #search-recipes.focus() then set #search-recipes.selectionStart to #search-recipes.value.length then set #search-recipes.selectionEnd to #search-recipes.value.length">top quality chicken filet</a></li>"#
    );
    Ok(())
}

#[tokio::test]
async fn test_keywords_ok() -> Result<()> {
    let (server, state) = build_server_logged_in(default_config()).await?;
    let _ = insert_basic_recipe(&state).await;

    let res = server.get(&url("kw:")).await;

    res.assert_status_ok();
    pretty_assertions::assert_eq!(
        res.text()
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" "),
        r#"<li><a tabindex="0" _="on click set #search-recipes.value to 'kw:tofu' then add .hidden to #search-suggestions-menu then call #search-recipes.focus() then set #search-recipes.selectionStart to #search-recipes.value.length then set #search-recipes.selectionEnd to #search-recipes.value.length">tofu</a></li><li><a tabindex="0" _="on click set #search-recipes.value to 'kw:vegetarian' then add .hidden to #search-suggestions-menu then call #search-recipes.focus() then set #search-recipes.selectionStart to #search-recipes.value.length then set #search-recipes.selectionEnd to #search-recipes.value.length">vegetarian</a></li>"#
    );
    Ok(())
}

#[tokio::test]
async fn test_tools_ok() -> Result<()> {
    let (server, state) = build_server_logged_in(default_config()).await?;
    let _ = insert_basic_recipe(&state).await;

    let res = server.get(&url("tool:")).await;

    res.assert_status_ok();
    pretty_assertions::assert_eq!(
        res.text()
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" "),
        r#"<li><a tabindex="0" _="on click set #search-recipes.value to 'tool:frying pan' then add .hidden to #search-suggestions-menu then call #search-recipes.focus() then set #search-recipes.selectionStart to #search-recipes.value.length then set #search-recipes.selectionEnd to #search-recipes.value.length">frying pan</a></li><li><a tabindex="0" _="on click set #search-recipes.value to 'tool:wok' then add .hidden to #search-suggestions-menu then call #search-recipes.focus() then set #search-recipes.selectionStart to #search-recipes.value.length then set #search-recipes.selectionEnd to #search-recipes.value.length">wok</a></li>"#
    );
    Ok(())
}

#[tokio::test]
async fn test_sources_ok() -> Result<()> {
    let (server, state) = build_server_logged_in(default_config()).await?;
    let _ = insert_basic_recipe(&state).await;

    let res = server.get(&url("src:")).await;

    res.assert_status_ok();
    pretty_assertions::assert_eq!(
        res.text()
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" "),
        r#"<li><a tabindex="0" _="on click set #search-recipes.value to 'src:www.allrecipes.com' then add .hidden to #search-suggestions-menu then call #search-recipes.focus() then set #search-recipes.selectionStart to #search-recipes.value.length then set #search-recipes.selectionEnd to #search-recipes.value.length">www.allrecipes.com</a></li>"#
    );
    Ok(())
}

#[tokio::test]
async fn test_invalid_term_ok() -> Result<()> {
    let (server, state) = build_server_logged_in(default_config()).await?;
    let _ = insert_basic_recipe(&state).await;

    let res = server.get(&url("source:")).await;

    res.assert_status_ok();
    assert_eq!(res.text(), "");
    Ok(())
}

async fn insert_basic_recipe(state: &AppState) -> Result<i64> {
    let user_id = User::all(&state.mm).await?[0].id;
    let settings = UserSettingDetails::get(&state.mm, user_id).await?;
    let (recipe, _) = a_complete_recipe_for_create();
    let recipe_id = Recipe::create(&state.mm, user_id, &recipe, &settings).await?;
    Ok(recipe_id)
}
