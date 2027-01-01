use std::str::FromStr;

use models::user::User;
use reqwest::Method;

use support::types::nonempty::NonEmptyString;
use test_db::default_config;
use test_harness::{assert_html, assert_must_be_logged_in, build_server_logged_in};

use crate::Result;

const BASE_URI: &str = "/recipes/add/digitise-dialog";

#[tokio::test]
async fn test_must_be_logged_in() -> Result<()> {
    assert_must_be_logged_in(Method::GET, BASE_URI).await
}

#[tokio::test]
async fn test_user_has_no_configured_providers_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server.get(BASE_URI).await;

    res.assert_status_ok();
    assert_html(
        &res,
        &[
            r#"<div class="text-sm"><div class="flex flex-col items-center gap-4 text-center"><div><h3 class="text-lg font-semibold">Set up an AI provider</h3><p class="text-sm">Recipe digitising uses a large language model (LLM) to turn your recipe into a structured format. To get started, connect an AI provider.</p><button class="btn btn-block btn-sm btn-primary w-full mt-2" onclick="openSettingsTab(event, 'connections')">Configure AI provider</button></div></div></div>"#,
        ],
    );
    Ok(())
}

#[tokio::test]
async fn test_user_has_configured_providers_ok() -> Result<()> {
    let (server, state) = build_server_logged_in(default_config()).await?;
    let users = User::all(&state.mm).await?;
    let user = users.first().unwrap();
    user.configure_api_provider_with_key(
        &mut *state.mm.pool.get().await?,
        &state.secrets,
        1,
        &NonEmptyString::from_str("hellofd").unwrap(),
    )
    .await?;

    let res = server.get(BASE_URI).await;

    res.assert_status_ok();
    assert_html(
        &res,
        &[
            // Model select
            r#"<fieldset class="fieldset"><legend class="fieldset-legend">Model</legend><select class="select block" id="model-select" name="model"><option disabled selected>Choose a model</option><hr><optgroup label="Anthropic"><option value="Anthropic;model-1">model-1</option></optgroup><hr></select><p class="link label"><a target="_blank" href="https://github.com/reaper47/recipya-rs/blob/main/docs/ai-model-comparison.md">model comparison guide</a></p></fieldset>"#,
            // File input
            r#"<fieldset class="fieldset"><legend class="fieldset-legend">Select one or more files</legend><input id="digitise-dialog-file" type="file" name="file" required class="file-input w-full" accept="image/jpeg,image/png,image/webp,application/pdf,.jpg,.jpeg,.png,.webp,.pdf,.doc,.docx,.odt,.rtf,.txt,.md" multiple></fieldset>"#,
            // Submit button
            r#"<button type="submit" class="btn btn-block btn-sm btn-primary w-full">Submit</button>"#,
        ],
    );
    Ok(())
}
