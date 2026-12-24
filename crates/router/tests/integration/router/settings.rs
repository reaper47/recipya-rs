use axum::http::{Method, StatusCode};
use url::Url;

use ::ai::provider::AnyProviderCredentials;
use config::DemoState;
use models::{Recipe, settings::UserSettingDetails, theme::Theme, user::User};
use nutrition::NutritionDataSource;
use router::schemas::settings::{
    BoldIngredientsPayload, NutritionSourcePayload, PaperSizeForm, ProviderCredentialsForm,
    ThemePayload, TzPayload,
};
use support::types::nonempty::NonEmptyString;
use test_db::default_config;
use test_fixtures::insert_other_user;
use test_harness::{
    assert_html, assert_must_be_logged_in, assert_not_in_html, assert_sse_message,
    build_server_logged_in, build_server_sse, build_server_sse_other_user,
};

use crate::{FSI, PDI, Result};

mod tests_settings {
    use auth::types::Email;

    use super::*;

    const BASE_URI: &str = "/settings";

    #[tokio::test]
    async fn test_must_be_logged_in_ok() -> Result<()> {
        assert_must_be_logged_in(Method::GET, BASE_URI).await
    }

    #[tokio::test]
    async fn test_server_and_conn_tabs_not_displayed_when_not_admin_ok() -> Result<()> {
        let server = build_server_sse_other_user(default_config(), &Email::demo())
            .await?
            .0;

        let res = server.get(BASE_URI).await;

        res.assert_status_ok();
        assert_html(
            &res,
            &[
                r#"<div id="settings-recipes""#,
                r#"<div id="settings-connections""#,
                r#"<div id="settings-data""#,
                r#"<div id="settings-account""#,
                r#"<div id="settings-about""#,
                r#"<div id="providers" class="flex justify-between items-center text-sm">"#,
            ],
        );
        assert_not_in_html(
            &res,
            &[
                r#"<a class="setting-tab" _="on click add .hidden to the children of #settings-blocks then remove .hidden from #settings-admin">"#,
                r#"<a class="setting-tab" _="on click add .hidden to the children of #settings-blocks then remove .hidden from #settings-server">"#,
                r#"<a class="setting-tab" _="on click add .hidden to the children of #settings-blocks then remove .hidden from #settings-connections">"#,
                r#"<div id="settings-admin""#,
                r#"<div id="settings-server""#,
                r#"<div id="email-config" class="flex justify-between items-center text-sm">"#,
            ],
        )?;
        Ok(())
    }

    #[tokio::test]
    async fn test_demo_sees_fake_connection_data_ok() -> Result<()> {
        let mut config = default_config();
        config.states.demo = DemoState::On;
        let (server, _) = build_server_logged_in(config).await?;

        let res = server.get(BASE_URI).await;

        res.assert_status_ok();
        assert_html(
            &res,
            &[
                r#"<table class="table table-xs"><thead><tr><th></th><th>Setting</th><th>Environment</th><th>Value</th></tr></thead><tbody>"#,
                r"<td>Host</td><td>SMTP_HOST</td><td>smtp.gmail.com</td></tr>",
                r"<tr><th></th><td>From</td><td>SMTP_FROM_EMAIL</td><td>demo@demo.com</td></tr>",
                r"<tr><th></th><td>Username</td><td>SMTP_USERNAME</td><td>demo@demo.com</td></tr>",
                r"<tr><th></th><td>Password</td><td>SMTP_PASSWORD</td><td>Not displayed</td></tr></tbody></table></div>",
                // TODO: Add Azure OCR key and endpoint
            ],
        );
        Ok(())
    }

    #[tokio::test]
    async fn test_app_update_available_ok() -> Result<()> {
        // TODO: Write this test once the update available functionality is implemented.
        /*let (_test_db, mut config): (_, config::Config) = TestDb::new(None).await?;
        config.is_demo = true;
        let (server, state) = build_server_logged_in(config.clone()).await?;
        let res = server.get(BASE_URI).await;

        res.assert_status_ok();
        assert_html(res, vec![
            r##"<div><p class="font-semibold">Recipya Version</p><p class="text-sm mt-2">v1.3.0 (update available)</p><p class="text-xs">Last checked: 0001-01-01<br>Last updated: 0001-01-01<br><br>Read the <a class="link" href="https://recipya.musicavis.ca/about/changelog/v1.3.0" target="_blank">release notes</a></p></div><div class="flex flex-row self-start"><button class="btn btn-sm" hx-get="/update" hx-swap="none" hx-indicator="#fullscreen-loader">Update</button></div></div>"##,
        ]);*/
        Ok(())
    }

    #[tokio::test]
    async fn test_display_settings_ok() -> Result<()> {
        let (server, _) = build_server_logged_in(default_config()).await?;

        let res = server.get(BASE_URI).await;

        res.assert_status_ok();
        assert_html(
            &res,
            &[
                r#"<div class="flex flex-col menu-sm sm:flex-row sm:menu-md" hx-get="/settings" hx-trigger="language-changed from:body" _="install ReselectTab"><ul class="menu menu-horizontal flex-nowrap overflow-x-auto w-full sm:overflow-x-clip sm:w-48 sm:menu-vertical" _="on click remove .menu-active from .setting-tab then add .menu-active to closest <a/> to event.target">"#,
                r#"<ul class="menu menu-horizontal flex-nowrap overflow-x-auto w-full sm:overflow-x-clip sm:w-48 sm:menu-vertical" _="on click remove .menu-active from .setting-tab then add .menu-active to closest <a/> to event.target">"#,
                r#"<a id="settings-recipes-tab" class="setting-tab menu-active" _="on mousedown add .hidden to the children of #settings-blocks then remove .hidden from #settings-recipes">"#,
                r#"<a id="settings-general-tab" class="setting-tab" _="on mousedown add .hidden to the children of #settings-blocks then remove .hidden from #settings-general">"#,
                r#"<a id="settings-connections-tab" class="setting-tab" _="on mousedown add .hidden to the children of #settings-blocks then remove .hidden from #settings-connections">"#,
                r#"<a id="settings-data-tab" class="setting-tab" _="on mousedown add .hidden to the children of #settings-blocks then remove .hidden from #settings-data">"#,
                r#"<a id="settings-server-tab" class="setting-tab" _="on mousedown add .hidden to the children of #settings-blocks then remove .hidden from #settings-server">"#,
                r#"<a id="settings-admin-tab" class="setting-tab" _="on mousedown add .hidden to the children of #settings-blocks then remove .hidden from #settings-admin">"#,
                r#"<a id="settings-account-tab" class="setting-tab" _="on mousedown add .hidden to the children of #settings-blocks then remove .hidden from #settings-account">"#,
                r#"<a id="settings-about-tab" class="setting-tab" _="on mousedown add .hidden to the children of #settings-blocks then remove .hidden from #settings-about">"#,
                r#"<div id="settings-blocks" class="w-full md:h-[50vh] md:max-h-[50vh]" style="padding-right: 1rem">"#,
                r#"<div id="settings-recipes" class="p-3 md:h-[50vh] overflow-y-auto">"#,
                r#"<div id="settings-general" class="p-3 max-h-96 hidden">"#,
                r#"<div id="settings-connections" class="p-3 overflow-y-auto hidden">"#,
                r#"<div id="settings-server" class="hidden p-3 md:max-h-96">"#,
                r#"<div id="settings-data" class="hidden p-3">"#,
                r#"<div id="settings-admin" class="hidden p-3 md:max-h-96">"#,
                r#"<div id="settings-account" class="hidden p-3 md:max-h-96">"#,
                r#"<div id="settings-about" class="hidden p-3 md:p-0 md:pr-4 hidden">"#,
                r#"<a href="https://translate.recipya.ca/" target="_blank" rel="noopener noreferrer"><img alt="Help improve translations." src="https://img.shields.io/badge/Translations-Help improve translations.-blue?logo=mozilla&amp;logoColor=white"></a>"#,
            ],
        );
        Ok(())
    }
}

mod tests_export {
    use super::*;

    const BASE_URI: &str = "/settings/export-data";
    const CONTENT_TYPE: &str = "application/x-www-form-urlencoded";

    #[tokio::test]
    async fn test_must_be_logged_in_ok() -> Result<()> {
        assert_must_be_logged_in(Method::GET, BASE_URI).await?;
        assert_must_be_logged_in(Method::POST, BASE_URI).await
    }

    mod tests_get {
        use test_models::a_complete_recipe_for_create;

        use super::*;

        #[tokio::test]
        async fn test_no_recipes_ok() -> Result<()> {
            let (server, mut ws_server, _) = build_server_sse(default_config()).await?;

            let res = server.get(BASE_URI).await;

            res.assert_status_not_found();
            assert_sse_message(&mut ws_server, r#"{"notification":{"type":"toast","message":"No recipes found.","status":"alert-warning","title":"Attention"}}"# ).await;
            Ok(())
        }

        #[tokio::test]
        async fn test_with_recipes_ok() -> Result<()> {
            let (server, state) = build_server_logged_in(default_config()).await?;
            let (recipe1, _) = a_complete_recipe_for_create();
            let (mut recipe2, _) = a_complete_recipe_for_create();
            recipe2.name = "Taco Tuesday".to_string();
            recipe2.category = Some("Meat".to_string());
            let user_id = User::all(&state.mm).await?[0].id;
            let settings = UserSettingDetails::get(&state.mm, user_id).await?;
            let _ = Recipe::create(&state.mm, user_id, &recipe1, &settings).await?;
            let _ = Recipe::create(&state.mm, user_id, &recipe2, &settings).await?;

            let res = server.get(BASE_URI).await;

            res.assert_status_ok();
            assert_html(
                &res,
                &[
                    r##"<form class="card bg-base-100 shadow-sm min-w-[50vw]" hx-post="/settings/export-data" hx-indicator="#export-data-spinner" hx-on:download-ready="document.querySelector('#export-data-dialog').close(); window.location.href = event.detail.url;">"##,
                    r#"<div class="card-body"><h3 class="mb-1 grid grid-flow-col"><label class="input input-sm"><svg class="h-[1em] opacity-50" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><g stroke-linejoin="round" stroke-linecap="round" stroke-width="2.5" fill="none" stroke="currentColor"><circle cx="11" cy="11" r="8"></circle><path d="m21 21-4.3-4.3"></path></g></svg><input type="search" placeholder="Search a recipe" _="on input show <tbody>tr/> in next <table/> when its textContent.toLowerCase() contains my value.toLowerCase()"></label><select required name="type" class="[display:ruby] md:block select select-sm w-fit place-self-end"><option value="json" selected>JSON</option><option value="markdown">Markdown</option><option value="pdf">PDF</option><option value="text">Text</option></select></h3>"#,
                    r#"<div class="overflow-auto h-[50vh]"><table class="table table-zebra table-sm"><thead><tr class="text-center"><th class="py-1 text-left"><label><input type="checkbox" class="checkbox" _="on change set &lt;input.checkbox-recipe-id/&gt;'s checked to my checked then call checkDataSubmit('checkbox-recipe-id', 'export-data-submit-button')"></label></th><th class="py-1">Name</th><th class="py-1">Favourite</th><th class="py-1">Rating</th><th class="py-1">Page</th><th class="py-1">Source</th></tr></thead><tbody id="search-results">"#,
                    r#"</tbody></table></div><div class="card-actions justify-end"><button type="button" class="btn btn-sm" onclick="const el = this.closest('dialog, [popover]'); el.matches('dialog') ? el.close() : el.hidePopover()">Cancel</button><div class="cursor-not-allowed"><button id="export-data-submit-button" type="submit" class="btn btn-sm" disabled=""><img class="htmx-indicator" id="export-data-submit-button-spinner" src="/public/img/bars.svg" alt="Loading…"><svg class="size-6" xmlns="http://www.w3.org/2000/svg" fill="black" viewBox="0 0 24 24" stroke="currentColor"><path d="M16 11v5H2v-5H0v5a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-5z"></path><path d="m9 14 5-6h-4V0H8v8H4z"></path></svg></button></div></div></div></form>"#,
                ],
            );
            Ok(())
        }
    }

    mod tests_post {
        use axum_htmx::HX_TRIGGER;

        use models::download::Download;
        use test_models::a_complete_recipe_for_create;

        use super::*;

        #[tokio::test]
        async fn test_export_invalid_payload_ok() -> Result<()> {
            let (server, _) = build_server_logged_in(default_config()).await?;

            let res = server
                .post(BASE_URI)
                .content_type(CONTENT_TYPE)
                .bytes(b"type=hello".as_ref().into())
                .await;

            res.assert_status_unprocessable_entity();
            Ok(())
        }

        #[tokio::test]
        async fn test_empty_recipe_ids_ok() -> Result<()> {
            let (server, mut ws_server, _) = build_server_sse(default_config()).await?;

            let res = server
                .post(BASE_URI)
                .content_type(CONTENT_TYPE)
                .bytes(b"type=json&recipe_ids=".as_ref().into())
                .await;

            res.assert_status_bad_request();
            assert_sse_message(
                    &mut ws_server,
                    r#"{"notification":{"type":"toast","message":"No recipes selected for export.","status":"alert-warning","title":"Attention"}}"#,
                )
                .await;
            Ok(())
        }

        #[tokio::test]
        async fn test_export_json_ok() -> Result<()> {
            let (server, state) = build_server_logged_in(default_config()).await?;
            let user_id = User::all(&state.mm).await?[0].id;
            let settings = UserSettingDetails::get(&state.mm, user_id).await?;
            let (recipe, _) = a_complete_recipe_for_create();
            let recipe_id = Recipe::create(&state.mm, user_id, &recipe, &settings).await?;

            let res = server
                .post(BASE_URI)
                .content_type(CONTENT_TYPE)
                .bytes(
                    format!("type=json&recipe-ids={recipe_id}")
                        .into_bytes()
                        .into(),
                )
                .await;

            res.assert_status_ok();
            let hx_trigger = res.header(HX_TRIGGER);
            let hx_str = hx_trigger.to_str()?;
            assert!(hx_str.contains("downloadReady"));
            assert!(hx_str.contains("/download?token="));
            let token_str = hx_str
                .split_once("/download?token=")
                .and_then(|(_, after)| after.split('"').next())
                .expect("HX-Trigger should contain a download token");
            let token = token_str.parse::<uuid::Uuid>()?;
            let dl = Download::find_by_token(&state.mm, token).await?.unwrap();
            assert_eq!(dl.user_id, user_id);
            cfg_select! {
                windows => assert!(dl.file_path.contains(r"\AppData\Local\Temp\recipya-data-export.zip")),
                _ => assert_eq!(dl.file_path, "/tmp/recipya-data-export.zip")
            };
            Ok(())
        }

        #[tokio::test]
        async fn test_export_multiple_recipes_ok() -> Result<()> {
            let (server, state) = build_server_logged_in(default_config()).await?;
            let user_id = User::all(&state.mm).await?[0].id;
            let settings = UserSettingDetails::get(&state.mm, user_id).await?;
            let (recipe, _) = a_complete_recipe_for_create();
            let id1 = Recipe::create(&state.mm, user_id, &recipe, &settings).await?;
            let (mut recipe, _) = a_complete_recipe_for_create();
            recipe.name = "Recipe 2".to_string();
            let id2 = Recipe::create(&state.mm, user_id, &recipe, &settings).await?;

            let res = server
                .post(BASE_URI)
                .content_type(CONTENT_TYPE)
                .bytes(
                    format!("type=json&recipe-ids={id1}&recipe-ids={id2}")
                        .into_bytes()
                        .into(),
                )
                .await;

            res.assert_status_ok();
            let hx_trigger = res.header("HX-Trigger");
            assert!(hx_trigger.to_str()?.contains("downloadReady"));
            Ok(())
        }

        #[tokio::test]
        async fn test_export_nonexistent_recipe_ids_broadcasts_error_ok() -> Result<()> {
            let (server, mut ws_server, _) = build_server_sse(default_config()).await?;

            let res = server
                .post(BASE_URI)
                .content_type(CONTENT_TYPE)
                .bytes(
                    format!("type=json&recipe-ids={}", i64::MAX)
                        .into_bytes()
                        .into(),
                )
                .await;

            res.assert_status_internal_server_error();
            assert_sse_message(
                    &mut ws_server,
                    r#"{"notification":{"type":"toast","message":"Error fetching recipes.","status":"alert-error","title":"Operation failed"}}"#,
                )
                .await;
            Ok(())
        }
    }
}

mod tests_nutrition {
    use super::*;

    const BASE_URI: &str = "/settings/nutrition/source";

    #[tokio::test]
    async fn test_must_be_logged_in_ok() -> Result<()> {
        assert_must_be_logged_in(Method::POST, BASE_URI).await
    }

    #[tokio::test]
    async fn test_post_set_same_nutrition_source_ok() -> Result<()> {
        let (server, state) = build_server_logged_in(default_config()).await?;
        let users = User::all(&state.mm).await?;

        let res = server
            .post(BASE_URI)
            .form(&NutritionSourcePayload {
                nutrition_source: NutritionDataSource::USDAFoodDataCentral.to_string(),
            })
            .await;

        res.assert_status(StatusCode::NO_CONTENT);
        let got = UserSettingDetails::get(&state.mm, users[0].id).await?;
        pretty_assertions::assert_eq!(
            got.nutrition_source,
            NutritionDataSource::USDAFoodDataCentral
        );
        Ok(())
    }
}

mod tests_bold_ingredients {
    use super::*;

    const BASE_URI: &str = "/settings/bold-ingredients";

    #[tokio::test]
    async fn test_bold_ing_must_be_logged_in_ok() -> Result<()> {
        assert_must_be_logged_in(Method::POST, BASE_URI).await
    }

    #[tokio::test]
    async fn test_update_bold_ingredients_for_user_on_ok() -> Result<()> {
        let (server, state) = build_server_logged_in(default_config()).await?;
        let user_id = User::all(&state.mm).await?[0].id;

        let res = server
            .post(BASE_URI)
            .form(&BoldIngredientsPayload {
                is_bold_ingredients: Some("on".into()),
            })
            .await;

        res.assert_status_no_content();
        let got = UserSettingDetails::get(&state.mm, user_id).await?;
        assert!(got.is_bold_ingredients);
        Ok(())
    }

    #[tokio::test]
    async fn test_update_bold_ingredients_for_user_off_ok() -> Result<()> {
        let (server, state) = build_server_logged_in(default_config()).await?;
        let user_id = User::all(&state.mm).await?[0].id;

        let res = server
            .post(BASE_URI)
            .form(&BoldIngredientsPayload {
                is_bold_ingredients: None,
            })
            .await;

        res.assert_status_no_content();
        let got = UserSettingDetails::get(&state.mm, user_id).await?;
        assert!(!got.is_bold_ingredients);
        Ok(())
    }
}

mod tests_language {
    use models::language::Language;
    use router::schemas::settings::LanguagePayload;

    use super::*;

    const BASE_URI: &str = "/settings/language";

    #[tokio::test]
    async fn test_language_must_be_logged_in_ok() -> Result<()> {
        assert_must_be_logged_in(Method::POST, BASE_URI).await
    }

    #[tokio::test]
    async fn test_set_new_language_ok() -> Result<()> {
        let (server, state) = build_server_logged_in(default_config()).await?;
        let user_id = User::all(&state.mm).await?[0].id;
        let id = Language::get_all(&state.mm)
            .await?
            .iter()
            .find(|l| &l.locale == "fr-CA")
            .map_or_default(|l| l.id);

        let res = server
            .post(BASE_URI)
            .form(&LanguagePayload { locale: id })
            .await;

        res.assert_status_no_content();
        let got = UserSettingDetails::get(&state.mm, user_id).await?;
        assert_eq!(got.selected_locale, "fr-CA");
        Ok(())
    }
}

mod providers {
    use super::*;

    const ANTHROPIC_API_KEY: &str = "sk-ant-api03-AbCdEfGhIjKlMnOpQrStUvWxYz0123456789_-AbCdEfGhIjKlMnOpQrStUvWxYz0123456789_-AbCdEfGhIjKlMnOpQ-XXXXXXXX";

    mod api_keys {
        use super::*;

        const BASE_URL: &str = "/settings/providers/api-keys";

        #[tokio::test]
        async fn test_create_provider_key_must_be_logged_in_ok() -> Result<()> {
            assert_must_be_logged_in(Method::POST, BASE_URL).await
        }

        #[tokio::test]
        async fn test_post_new_api_key_and_endpoint_empty_ok() -> Result<()> {
            let (server, mut ws_server, _) = build_server_sse(default_config()).await?;

            let res = server
                .post(BASE_URL)
                .form(&ProviderCredentialsForm {
                    provider_id: 1,
                    key: None,
                    endpoint: None,
                })
                .await;

            res.assert_status_bad_request();
            assert_sse_message(&mut ws_server, r#"{"notification":{"type":"toast","message":"Payload cannot be empty.","status":"alert-error","title":"Operation failed"}}"#).await;
            Ok(())
        }

        #[tokio::test]
        #[tracing_test::traced_test]
        async fn test_post_new_api_key_only_ok() -> Result<()> {
            let (server, mut ws_server, _) = build_server_sse(default_config()).await?;

            let res = server
                .post(BASE_URL)
                .form(&ProviderCredentialsForm {
                    provider_id: 1,
                    key: Some(ANTHROPIC_API_KEY.into()),
                    endpoint: None,
                })
                .await;

            res.assert_status(StatusCode::CREATED);
            assert_sse_message(&mut ws_server, r#"{"notification":{"type":"toast","message":"Provider has been added successfully.","status":"alert-info","title":"Success"}}"#).await;
            assert_html(
                &res,
                &[
                    // Configured providers: heading
                    r#"<p class="font-semibold pb-2">Configured providers</p>"#,
                    // Configured providers: row index and name
                    r#"<div class="text-4xl font-thin opacity-30 tabular-nums">1</div><div class="list-col-grow"><div>Anthropic</div>"#,
                    // Configured providers: masked credentials
                    r#"<div class="description"><div id="provider-credentials-1" class="text-xs uppercase font-semibold opacity-60"><p>API key: *****XXXX</p></div></div>"#,
                    // Configured providers: edit form
                    r##"<div class="form-container w-full hidden p-0"><form hx-put="/settings/providers/api-keys/1" hx-target="previous div.description" hx-target="#provider-credentials-1" hx-on::after-request="if (event.detail.successful) cancelConfigureProvider(event)"><input type="hidden" name="provider-id" value="1"><fieldset class="fieldset"><legend class="fieldset-legend">API key</legend><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" value="XXXX" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></fieldset>"##,
                    // Configured providers: edit form cancel button
                    r#"<button type="button" class="btn btn-sm btn-error join-item" onclick="cancelConfigureProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path></svg></button>"#,
                    // Configured providers: edit form submit button
                    r#"<button type="submit" class="btn btn-sm btn-success join-item"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m4.5 12.75 6 6 9-13.5"></svg></button>"#,
                    // Configured providers: edit button
                    r#"<button class="btn btn-square btn-ghost" title="Edit" onclick="editConfiguredProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="size-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15.232 5.232l3.536 3.536m-2.036-5.036a2.5 2.5 0 113.536 3.536L6.5 21.036H3v-3.572L16.732 3.732z"></path></svg></button>"#,
                    // Configured providers: test connection button
                    r#"<button class="btn btn-square btn-ghost" title="Test connection" onclick="testConnectionConfiguredProvider(event, 1)"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0 3.181 3.183a8.25 8.25 0 0 0 13.803-3.7M4.031 9.865a8.25 8.25 0 0 1 13.803-3.7l3.181 3.182m0-4.991v4.99"></path></svg></button>"#,
                    // Configured providers: delete button
                    &format!(
                        r##"<button class="btn btn-square btn-ghost" title="Delete" hx-confirm="Are you sure you want to delete the '{FSI}Anthropic{PDI}' provider?" hx-delete="/settings/providers/api-keys/1" hx-target="#settings-connections-ai-providers"><svg xmlns="http://www.w3.org/2000/svg" class="size-6 hover:text-red-600" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m14.74 9-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 0 1-2.244 2.077H8.084a2.25 2.25 0 0 1-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 0 0-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 0 1 3.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 0 0-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 0 0-7.5 0"></path></svg></button>"##
                    ),
                ],
            );
            Ok(())
        }

        #[tokio::test]
        async fn test_settings_post_new_endpoint_only_ok() -> Result<()> {
            let (server, mut ws_server, _) = build_server_sse(default_config()).await?;

            let res = server
                .post(BASE_URL)
                .form(&ProviderCredentialsForm {
                    provider_id: 1,
                    key: None,
                    endpoint: Some(Url::parse("http://localhost:11434").unwrap()),
                })
                .await;

            res.assert_status(StatusCode::CREATED);
            assert_sse_message(&mut ws_server, r#"{"notification":{"type":"toast","message":"Provider has been added successfully.","status":"alert-info","title":"Success"}}"#).await;
            assert_html(
                &res,
                &[
                    // Configured providers: heading
                    r#"<p class="font-semibold pb-2">Configured providers</p>"#,
                    // Configured providers: row index and name
                    r#"<div class="text-4xl font-thin opacity-30 tabular-nums">1</div><div class="list-col-grow"><div>Anthropic</div>"#,
                    // Configured providers: credentials
                    r#"<div class="description"><div id="provider-credentials-1" class="text-xs uppercase font-semibold opacity-60"><p>Endpoint URL: http://localhost:11434/</p></div></div>"#,
                    // Configured providers: edit form
                    r##"<div class="form-container w-full hidden p-0"><form hx-put="/settings/providers/api-keys/1" hx-target="previous div.description" hx-target="#provider-credentials-1" hx-on::after-request="if (event.detail.successful) cancelConfigureProvider(event)"><input type="hidden" name="provider-id" value="1"><fieldset class="fieldset"><legend class="fieldset-legend">Endpoint URL</legend><input required type="text" class="input input-sm rounded border p-2" name="endpoint" placeholder="Endpoint URL" value="http://localhost:11434/" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></fieldset>"##,
                    // Configured providers: edit form cancel button
                    r#"<button type="button" class="btn btn-sm btn-error join-item" onclick="cancelConfigureProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path></svg></button>"#,
                    // Configured providers: edit form submit button
                    r#"<button type="submit" class="btn btn-sm btn-success join-item"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m4.5 12.75 6 6 9-13.5"></svg></button>"#,
                    // Configured providers: edit button
                    r#"<button class="btn btn-square btn-ghost" title="Edit" onclick="editConfiguredProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="size-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15.232 5.232l3.536 3.536m-2.036-5.036a2.5 2.5 0 113.536 3.536L6.5 21.036H3v-3.572L16.732 3.732z"></path></svg></button>"#,
                    // Configured providers: test connection button
                    r#"<button class="btn btn-square btn-ghost" title="Test connection" onclick="testConnectionConfiguredProvider(event, 1)"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0 3.181 3.183a8.25 8.25 0 0 0 13.803-3.7M4.031 9.865a8.25 8.25 0 0 1 13.803-3.7l3.181 3.182m0-4.991v4.99"></path></svg></button>"#,
                    // Configured providers: test connection button
                    r#"<button class="btn btn-square btn-ghost" title="Test connection" onclick="testConnectionConfiguredProvider(event, 1)"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0 3.181 3.183a8.25 8.25 0 0 0 13.803-3.7M4.031 9.865a8.25 8.25 0 0 1 13.803-3.7l3.181 3.182m0-4.991v4.99"></path></svg></button>"#,
                    // Configured providers: delete button
                    &format!(
                        r##"<button class="btn btn-square btn-ghost" title="Delete" hx-confirm="Are you sure you want to delete the '{FSI}Anthropic{PDI}' provider?" hx-delete="/settings/providers/api-keys/1" hx-target="#settings-connections-ai-providers"><svg xmlns="http://www.w3.org/2000/svg" class="size-6 hover:text-red-600" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m14.74 9-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 0 1-2.244 2.077H8.084a2.25 2.25 0 0 1-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 0 0-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 0 1 3.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 0 0-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 0 0-7.5 0"></path></svg></button>"##
                    ),
                ],
            );
            Ok(())
        }

        #[tokio::test]
        async fn test_post_new_api_and_endpoint_ok() -> Result<()> {
            let (server, mut ws_server, _) = build_server_sse(default_config()).await?;

            let res = server
                .post(BASE_URL)
                .form(&ProviderCredentialsForm {
                    provider_id: 1,
                    key: Some(ANTHROPIC_API_KEY.into()),
                    endpoint: Some(Url::parse("http://localhost:11434").unwrap()),
                })
                .await;

            res.assert_status(StatusCode::CREATED);
            assert_sse_message(&mut ws_server, r#"{"notification":{"type":"toast","message":"Provider has been added successfully.","status":"alert-info","title":"Success"}}"#).await;
            assert_html(
                &res,
                &[
                    // Configured providers: heading
                    r#"<p class="font-semibold pb-2">Configured providers</p>"#,
                    // Configured providers: row index and name
                    r#"<div class="text-4xl font-thin opacity-30 tabular-nums">1</div><div class="list-col-grow"><div>Anthropic</div>"#,
                    // Configured providers: credentials (API key and endpoint)
                    r#"<div class="description"><div id="provider-credentials-1" class="text-xs uppercase font-semibold opacity-60"><p>API key: *****XXXX</p><p>Endpoint URL: http://localhost:11434/</p></div></div>"#,
                    // Configured providers: edit form (API key and endpoint fields)
                    r##"<div class="form-container w-full hidden p-0"><form hx-put="/settings/providers/api-keys/1" hx-target="previous div.description" hx-target="#provider-credentials-1" hx-on::after-request="if (event.detail.successful) cancelConfigureProvider(event)"><input type="hidden" name="provider-id" value="1"><fieldset class="fieldset"><legend class="fieldset-legend">API key</legend><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" value="XXXX" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></fieldset><fieldset class="fieldset"><legend class="fieldset-legend">Endpoint URL</legend><input required type="text" class="input input-sm rounded border p-2" name="endpoint" placeholder="Endpoint URL" value="http://localhost:11434/" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></fieldset>"##,
                    // Configured providers: edit form cancel button
                    r#"<button type="button" class="btn btn-sm btn-error join-item" onclick="cancelConfigureProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path></svg></button>"#,
                    // Configured providers: edit form submit button
                    r#"<button type="submit" class="btn btn-sm btn-success join-item"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m4.5 12.75 6 6 9-13.5"></svg></button>"#,
                    // Configured providers: edit button
                    r#"<button class="btn btn-square btn-ghost" title="Edit" onclick="editConfiguredProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="size-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15.232 5.232l3.536 3.536m-2.036-5.036a2.5 2.5 0 113.536 3.536L6.5 21.036H3v-3.572L16.732 3.732z"></path></svg></button>"#,
                    // Configured providers: test connection button
                    r#"<button class="btn btn-square btn-ghost" title="Test connection" onclick="testConnectionConfiguredProvider(event, 1)"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0 3.181 3.183a8.25 8.25 0 0 0 13.803-3.7M4.031 9.865a8.25 8.25 0 0 1 13.803-3.7l3.181 3.182m0-4.991v4.99"></path></svg></button>"#,
                    // Configured providers: delete button
                    &format!(
                        r##"<button class="btn btn-square btn-ghost" title="Delete" hx-confirm="Are you sure you want to delete the '{FSI}Anthropic{PDI}' provider?" hx-delete="/settings/providers/api-keys/1" hx-target="#settings-connections-ai-providers"><svg xmlns="http://www.w3.org/2000/svg" class="size-6 hover:text-red-600" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m14.74 9-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 0 1-2.244 2.077H8.084a2.25 2.25 0 0 1-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 0 0-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 0 1 3.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 0 0-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 0 0-7.5 0"></path></svg></button>"##
                    ),
                ],
            );
            Ok(())
        }
    }

    mod api_key {
        use ::ai::provider::ProviderCategory;

        use super::*;

        fn url(provider_id: i64) -> String {
            format!("/settings/providers/api-keys/{provider_id}")
        }

        #[tokio::test]
        async fn test_provider_key_must_be_logged_in_ok() -> Result<()> {
            assert_must_be_logged_in(Method::PUT, &url(1)).await?;
            assert_must_be_logged_in(Method::DELETE, &url(1)).await
        }

        #[tokio::test]
        async fn test_delete_provider_not_exists_ok() -> Result<()> {
            let (server, mut ws_server, state) = build_server_sse(default_config()).await?;
            let mm = &state.mm;
            let user = User::all(mm).await?[0].clone();
            let key = NonEmptyString::try_from("hello1")?;
            user.configure_api_provider_with_key(
                &mut *mm.pool.get().await?,
                &state.secrets,
                1,
                &key,
            )
            .await?;
            let (_, num_before) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;

            let res = server.delete(&url(99)).await;

            res.assert_status_ok();
            assert_sse_message(&mut ws_server, r#"{"notification":{"type":"toast","message":"Provider has been deleted.","status":"alert-info","title":"Success"}}"#).await;
            let (_, num_after) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;
            assert_eq!(num_before.0.len(), num_after.0.len());
            assert_html(
                &res,
                &[r#"<div class="py-2"><p class="font-semibold pb-2">Unconfigured providers</p>"#],
            );
            Ok(())
        }

        #[tokio::test]
        async fn test_delete_provider_exists_ok() -> Result<()> {
            let (server, mut ws_server, state) = build_server_sse(default_config()).await?;
            let mm = &state.mm;
            let user = User::all(mm).await?[0].clone();
            let key = NonEmptyString::try_from("hello1")?;
            user.configure_api_provider_with_key(
                &mut *mm.pool.get().await?,
                &state.secrets,
                1,
                &key,
            )
            .await?;
            let (_, num_before) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;

            let res = server.delete(&url(1)).await;

            res.assert_status_ok();
            assert_sse_message(&mut ws_server, r#"{"notification":{"type":"toast","message":"Provider has been deleted.","status":"alert-info","title":"Success"}}"#).await;
            let (_, num_after) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;
            assert_eq!(num_after.0.len(), num_before.0.len() - 1);
            assert_html(
                &res,
                &[r#"<div class="py-2"><p class="font-semibold pb-2">Unconfigured providers</p>"#],
            );
            Ok(())
        }

        #[tokio::test]
        async fn test_edit_provider_no_credentials_ok() -> Result<()> {
            let (server, mut ws_server, _state) = build_server_sse(default_config()).await?;

            let res = server
                .put(&url(1))
                .form(&ProviderCredentialsForm {
                    provider_id: 1,
                    key: None,
                    endpoint: None,
                })
                .await;

            res.assert_status_bad_request();
            assert_sse_message(&mut ws_server, r#"{"notification":{"type":"toast","message":"Payload cannot be empty.","status":"alert-error","title":"Operation failed"}}"#).await;
            Ok(())
        }

        #[tokio::test]
        async fn test_edit_provider_key_only_ok() -> Result<()> {
            let (server, mut ws_server, state) = build_server_sse(default_config()).await?;
            let mm = &state.mm;
            let user = User::all(mm).await?[0].clone();
            let key = NonEmptyString::try_from("this-is-a-long-goodbye-hello")?;
            user.configure_api_provider_with_key(
                &mut *mm.pool.get().await?,
                &state.secrets,
                1,
                &key,
            )
            .await?;

            let res = server
                .put(&url(1))
                .form(&ProviderCredentialsForm {
                    provider_id: 1,
                    key: Some("this-is-a-long-goodbye".into()),
                    endpoint: None,
                })
                .await;

            res.assert_status_ok();
            assert_sse_message(&mut ws_server, r#"{"notification":{"type":"toast","message":"Provider credentials have been updated.","status":"alert-info","title":"Success"}}"#).await;
            let (_, (mut configured, _)) =
                user.api_providers(&state.mm, &ProviderCategory::Ai).await?;
            let first = configured.pop_first().unwrap();
            let AnyProviderCredentials::ApiKeyOnly(creds) = first.1 else {
                panic!("must have api key");
            };
            assert!(creds.api_key.as_ref().unwrap().key_hint.ends_with("dbye"));
            assert_html(
                &res,
                &[
                    r#"<div id="provider-credentials-1" class="text-xs uppercase font-semibold opacity-60"><p>API key: *****dbye</p></div>"#,
                ],
            );
            Ok(())
        }

        #[tokio::test]
        async fn test_edit_provider_endpoint_only_ok() -> Result<()> {
            let (server, mut ws_server, state) = build_server_sse(default_config()).await?;
            let mm = &state.mm;
            let user = User::all(mm).await?[0].clone();
            let endpoint = NonEmptyString::try_from("https://localhost:1434/api")?;
            user.configure_api_provider_with_endpoint(&mut *mm.pool.get().await?, 1, &endpoint)
                .await?;

            let res = server
                .put(&url(1))
                .form(&ProviderCredentialsForm {
                    provider_id: 1,
                    key: None,
                    endpoint: Some(Url::parse("https://localhost:1434/api").unwrap()),
                })
                .await;

            res.assert_status_ok();
            assert_sse_message(&mut ws_server, r#"{"notification":{"type":"toast","message":"Provider credentials have been updated.","status":"alert-info","title":"Success"}}"#).await;
            let (_, (mut configured, _)) =
                user.api_providers(&state.mm, &ProviderCategory::Ai).await?;
            let first = configured.pop_first().unwrap();
            let AnyProviderCredentials::EndpointOnly(creds) = first.1 else {
                panic!("must have endpoint");
            };
            assert!(creds.endpoint.as_deref().unwrap().ends_with("/api"));
            assert_html(
                &res,
                &[
                    r#"<div id="provider-credentials-1" class="text-xs uppercase font-semibold opacity-60"><p>Endpoint URL: https://localhost:1434/api</p></div>"#,
                ],
            );
            Ok(())
        }

        #[tokio::test]
        async fn test_edit_provider_key_and_endpoint_ok() -> Result<()> {
            let (server, mut ws_server, state) = build_server_sse(default_config()).await?;
            let mm = &state.mm;
            let user = User::all(mm).await?[0].clone();
            let key = NonEmptyString::try_from("this-is-a-long-goodbye-hello")?;
            let endpoint = NonEmptyString::try_from("https://localhost:1434/api")?;
            user.configure_api_provider_with_key(
                &mut *mm.pool.get().await?,
                &state.secrets,
                1,
                &key,
            )
            .await?;
            user.configure_api_provider_with_endpoint(&mut *mm.pool.get().await?, 1, &endpoint)
                .await?;

            let res = server
                .put(&url(1))
                .form(&ProviderCredentialsForm {
                    provider_id: 1,
                    key: Some("this-is-a-long-goodbye".into()),
                    endpoint: Some(Url::parse("https://localhost:1434/api").unwrap()),
                })
                .await;

            res.assert_status_ok();
            assert_sse_message(&mut ws_server, r#"{"notification":{"type":"toast","message":"Provider credentials have been updated.","status":"alert-info","title":"Success"}}"#).await;
            let (_, (mut configured, _)) =
                user.api_providers(&state.mm, &ProviderCategory::Ai).await?;
            let first = configured.pop_first().unwrap();
            let AnyProviderCredentials::ApiKeyAndEndpoint(creds) = first.1 else {
                panic!("must have a key and endpoint");
            };
            assert!(creds.api_key.as_ref().unwrap().key_hint.ends_with("dbye"));
            assert!(creds.endpoint.as_deref().unwrap().ends_with("/api"));
            assert_html(
                &res,
                &[
                    r#"<div id="provider-credentials-1" class="text-xs uppercase font-semibold opacity-60"><p>API key: *****dbye</p><p>Endpoint URL: https://localhost:1434/api</p></div>"#,
                ],
            );
            Ok(())
        }
    }
}

mod tests_paper_size {
    use super::*;

    const BASE_URI: &str = "/settings/paper-size";

    #[tokio::test]
    async fn test_must_be_logged_in_ok() -> Result<()> {
        assert_must_be_logged_in(Method::POST, BASE_URI).await
    }

    #[tokio::test]
    async fn test_update_paper_size_for_user_ok() -> Result<()> {
        let (server, state) = build_server_logged_in(default_config()).await?;
        let user_id = User::all(&state.mm).await?[0].id;

        let res = server
            .post(BASE_URI)
            .form(&PaperSizeForm { paper_size: 3 })
            .await;

        res.assert_status_ok();
        let got = UserSettingDetails::get(&state.mm, user_id).await?;
        assert_eq!(got.paper_size_id, 3);
        Ok(())
    }
}

mod tests_timezone {
    use jiff::tz::TimeZone;

    use super::*;

    const BASE_URI: &str = "/settings/tz";

    #[tokio::test]
    async fn test_tz_must_be_logged_in_ok() -> Result<()> {
        assert_must_be_logged_in(Method::POST, BASE_URI).await
    }

    #[tokio::test]
    async fn test_set_valid_tz_ok() -> Result<()> {
        let (server, state) = build_server_logged_in(default_config()).await?;
        let user_id = User::all(&state.mm).await?[0].id;

        let res = server
            .post(BASE_URI)
            .form(&TzPayload {
                tz: TimeZone::get("America/Montreal")?,
            })
            .await;

        res.assert_status_ok();
        let user = UserSettingDetails::get(&state.mm, user_id).await?;
        assert_eq!(user.tz_name(), "America/Montreal");
        Ok(())
    }
}

mod tests_themes {
    use auth::types::Email;

    use super::*;

    const BASE_URI: &str = "/settings/theme";

    #[tokio::test]
    async fn test_post_change_password_must_be_logged_in_ok() -> Result<()> {
        assert_must_be_logged_in(Method::POST, &format!("{BASE_URI}-default")).await?;
        assert_must_be_logged_in(Method::POST, &format!("{BASE_URI}-selected")).await?;
        Ok(())
    }

    #[tokio::test]
    async fn test_set_default_theme_must_be_admin_err() -> Result<()> {
        let server = build_server_sse_other_user(default_config(), &Email::demo())
            .await?
            .0;

        let res = server
            .post(&format!("{BASE_URI}-default"))
            .form(&ThemePayload {
                theme: Theme::Aqua.to_string(),
            })
            .await;

        res.assert_status(StatusCode::FORBIDDEN);
        Ok(())
    }

    #[tokio::test]
    async fn test_set_default_theme_ok() -> Result<()> {
        let (server, state) = build_server_logged_in(default_config()).await?;
        let other_user = insert_other_user(&state.mm, "slava@ukraini.ua").await?;
        let users = User::all(&state.mm).await?;

        let res = server
            .post(&format!("{BASE_URI}-default"))
            .form(&ThemePayload {
                theme: Theme::Aqua.to_string(),
            })
            .await;

        res.assert_status(StatusCode::NO_CONTENT);
        let got1 = UserSettingDetails::get(&state.mm, users[0].id).await?;
        let got2 = UserSettingDetails::get(&state.mm, other_user.id).await?;
        pretty_assertions::assert_eq!(got1.default_theme, Theme::Aqua);
        pretty_assertions::assert_eq!(got2.default_theme, Theme::Aqua);
        Ok(())
    }

    #[tokio::test]
    async fn test_set_selected_theme_ok() -> Result<()> {
        let (server, state) = build_server_logged_in(default_config()).await?;
        let users = User::all(&state.mm).await?;

        let res = server
            .post(&format!("{BASE_URI}-selected"))
            .form(&ThemePayload {
                theme: Theme::Winter.to_string(),
            })
            .await;

        res.assert_status(StatusCode::NO_CONTENT);
        let got = UserSettingDetails::get(&state.mm, users[0].id).await?;
        pretty_assertions::assert_eq!(got.selected_theme, Theme::Winter);
        Ok(())
    }
}
