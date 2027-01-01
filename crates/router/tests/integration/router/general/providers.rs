use std::str::FromStr;

use axum_test::TestServer;
use reqwest::Method;

use models::user::User;
use support::types::nonempty::NonEmptyString;
use test_db::default_config;
use test_fixtures::insert_other_user;
use test_harness::login_as;
use test_harness::{
    assert_html, assert_must_be_logged_in, assert_not_in_html, build_server_logged_in,
};

use crate::{FSI, PDI, Result};

mod ai {
    use super::*;

    const BASE_URL: &str = "/providers/ai";

    const APPLY_FOR_ALL_CHECKBOX: &str = r#"<label class="flex justify-between items-center text-sm mt-3 pb-2" for="settings-connections-apply-for-all"><div><span class="font-semibold">Apply for all users</span><br><span class="text-xs">Use the same credentials of all configured providers for all users.</span></div><input class="checkbox" id="settings-connections-apply-for-all" type="checkbox" name="apply-for-all" checked hx-post="/settings/providers/use-admin-credentials" hx-trigger="click"></label>"#;
    const CONFIGURED_HEADING: &str = r#"<p class="font-semibold pb-2">Configured providers</p>"#;
    const UNCONFIGURED_HEADING: &str =
        r#"<p class="font-semibold pb-2">Unconfigured providers</p>"#;
    const ADMIN_NOTICE: &str =
        r#"<p class="text-sm">The administrator has set the credentials for your providers.</p>"#;
    const PROVIDER_SELECT: &str = r#"<select id="ai-provider-type" name="type" class="select select-sm w-fit col-span-1" onchange="switchAiProviderConfig(event)"><option value="" disabled selected>Please choose a provider</option><option value="provider-1">Anthropic</option><option value="provider-2">DeepSeek</option><option value="provider-3">Fireworks</option><option value="provider-4">Gemini</option><option value="provider-5">GitHub Copilot</option><option value="provider-6">llama.cpp</option><option value="provider-7">Ollama</option><option value="provider-8">Ollama Cloud</option><option value="provider-9">OMLX</option><option value="provider-10">OpenAI</option><option value="provider-11">Together</option><option value="provider-12">xAI</option></select>"#;
    const NEW_CANCEL_BUTTON: &str = r#"<button class="hidden btn btn-sm btn-outline btn-error" onclick="cancelSwitchAiProviderConfig(event)"><svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path></svg></button>"#;
    const NEW_SUBMIT_BUTTON: &str = r#"<button class="hidden btn btn-sm btn-outline btn-primary" onclick="submitNewAiProviderConfig(event)"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m4.5 12.75 6 6 9-13.5"></svg></button>"#;
    const ROW_NAME: &str = r#"<div class="text-4xl font-thin opacity-30 tabular-nums">1</div><div class="list-col-grow"><div>Anthropic</div>"#;
    const MASKED_CREDENTIALS: &str = r#"<div class="description"><div id="provider-credentials-1" class="text-xs uppercase font-semibold opacity-60"><p>API key: *****obye</p></div></div>"#;
    const EDIT_FORM: &str = r##"<div class="form-container w-full hidden p-0"><form hx-put="/settings/providers/api-keys/1" hx-target="previous div.description" hx-target="#provider-credentials-1" hx-on::after-request="if (event.detail.successful) cancelConfigureProvider(event)"><input type="hidden" name="provider-id" value="1"><fieldset class="fieldset"><legend class="fieldset-legend">API key</legend><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" value="obye" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></fieldset>"##;
    const EDIT_CANCEL_BUTTON: &str = r#"<button type="button" class="btn btn-sm btn-error join-item" onclick="cancelConfigureProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path></svg></button>"#;
    const EDIT_SUBMIT_BUTTON: &str = r#"<button type="submit" class="btn btn-sm btn-success join-item"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m4.5 12.75 6 6 9-13.5"></svg></button>"#;
    const EDIT_BUTTON: &str = r#"<button class="btn btn-square btn-ghost" title="Edit" onclick="editConfiguredProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="size-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15.232 5.232l3.536 3.536m-2.036-5.036a2.5 2.5 0 113.536 3.536L6.5 21.036H3v-3.572L16.732 3.732z"></path></svg></button>"#;
    const KEY_INPUT: &str = r#"<input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other">"#;
    const KEY_INPUT_WITH_MARGIN: &str = r#"<input required type="password" class="input input-sm rounded border p-2 mb-1" name="key" placeholder="API key" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other">"#;
    const ENDPOINT_INPUT: &str = r#"<input required type="text" class="input input-sm rounded border p-2" name="endpoint" placeholder="Endpoint URL" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other">"#;

    fn form_open(id: u32) -> String {
        format!(
            r##"<form id="provider-{id}-form" class="w-full hidden" data-provider="provider-{id}" hx-post="/settings/providers/api-keys" hx-target="#settings-connections-ai-providers"><input type="hidden" name="provider-id" value="{id}">"##
        )
    }

    fn api_key_form(id: u32) -> String {
        let visit = match id {
            1 => {
                r#"<p class="pt-2">Visit the <a class="link" target="_blank" href="https://platform.claude.com/keys/api-keys">Anthropic dashboard</a> to generate an API key.</p>"#
            }
            2 => {
                r#"<p class="pt-2">Visit the <a class="link" target="_blank" href="https://platform.deepseek.com/api_keys">DeepSeek dashboard</a> to generate an API key.</p>"#
            }
            3 => {
                r#"<p class="pt-2">Visit the <a class="link" target="_blank" href="https://app.fireworks.ai/account/home">Fireworks dashboard</a> to generate an API key.</p>"#
            }
            4 => {
                r#"<p class="pt-2">Visit the <a class="link" target="_blank" href="https://aistudio.google.com/app/api-keys">Google AI dashboard</a> to generate an API key.</p>"#
            }
            5 => {
                r#"<p class="pt-2">Visit your <a class="link" target="_blank" href="https://github.com/settings/personal-access-tokens">GitHub settings</a> to generate a personal access token.</p>"#
            }
            8 => {
                r#"<p class="pt-2">Visit the <a class="link" target="_blank" href="https://ollama.com/settings/keys">Ollama dashboard</a> to generate an API key.</p>"#
            }
            10 => {
                r#"<p class="pt-2">Visit the <a class="link" target="_blank" href="https://platform.openai.com/api-keys">OpenAI dashboard</a> to generate an API key.</p>"#
            }
            11 => {
                r#"<p class="pt-2">Visit the <a class="link" target="_blank" href="https://api.together.ai/settings/projects/proj_Ci2Uy6NTGbMqg33vZ581y/api-keys">Together dashboard</a> to generate an API key.</p>"#
            }
            12 => {
                r#"<p class="pt-2">Visit the <a class="link" target="_blank" href="https://grok.com/dashboard/api-keys">xAI dashboard</a> to generate an API key.</p>"#
            }
            _ => unreachable!("api_key_form visit: {}", id),
        };

        format!(r"{}{KEY_INPUT}{visit}</form>", form_open(id))
    }

    fn endpoint_form(id: u32) -> String {
        let visit = match id {
            6 | 7 => r#"<p class="pt-2"></p>"#,
            _ => unreachable!("endpoint_for visit: {}", id),
        };
        format!("{}{ENDPOINT_INPUT}{visit}</form>", form_open(id))
    }

    fn key_and_endpoint_form(id: u32) -> String {
        format!(
            r#"{}{KEY_INPUT_WITH_MARGIN}{ENDPOINT_INPUT}<p class="pt-2"></p></form>"#,
            form_open(id)
        )
    }

    fn all_new_provider_forms() -> Vec<String> {
        (1..=12)
            .map(|id| match id {
                6 | 7 => endpoint_form(id),
                9 => key_and_endpoint_form(id),
                _ => api_key_form(id),
            })
            .collect()
    }

    fn delete_button() -> String {
        format!(
            r##"<button class="btn btn-square btn-ghost" title="Delete" hx-confirm="Are you sure you want to delete the '{FSI}Anthropic{PDI}' provider?" hx-delete="/settings/providers/api-keys/1" hx-target="#settings-connections-ai-providers"><svg xmlns="http://www.w3.org/2000/svg" class="size-6 hover:text-red-600" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m14.74 9-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 0 1-2.244 2.077H8.084a2.25 2.25 0 0 1-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 0 0-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 0 1 3.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 0 0-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 0 0-7.5 0"></path></svg></button>"##
        )
    }

    #[tokio::test]
    async fn test_get_ai_providers_must_be_logged_in_ok() -> Result<()> {
        assert_must_be_logged_in(Method::GET, BASE_URL).await
    }

    #[tokio::test]
    async fn test_fetch_ai_providers_none_configured_ok() -> Result<()> {
        let (server, _) = build_server_logged_in(default_config()).await?;

        let res = server.get(BASE_URL).await;

        res.assert_status_ok();
        let forms = all_new_provider_forms();
        let mut want = vec![
            UNCONFIGURED_HEADING,
            PROVIDER_SELECT,
            NEW_CANCEL_BUTTON,
            NEW_SUBMIT_BUTTON,
        ];
        want.extend(forms.iter().map(String::as_str));
        assert_html(&res, &want);
        Ok(())
    }

    #[tokio::test]
    async fn test_fetch_ai_providers_some_configured_ok() -> Result<()> {
        let (server, state) = build_server_logged_in(default_config()).await?;
        let user = User::all(&state.mm).await?[0].clone();
        user.configure_api_provider_with_key(
            &mut *state.mm.pool.get().await?,
            &state.secrets,
            1,
            &NonEmptyString::from_str("hello-goobye").unwrap(),
        )
        .await?;

        let res = server.get(BASE_URL).await;

        res.assert_status_ok();
        assert_html(
            &res,
            &[
                CONFIGURED_HEADING,
                ROW_NAME,
                MASKED_CREDENTIALS,
                EDIT_FORM,
                EDIT_CANCEL_BUTTON,
                EDIT_SUBMIT_BUTTON,
                EDIT_BUTTON,
                &delete_button(),
            ],
        );
        assert_not_in_html(&res, &[&api_key_form(1)])?;
        Ok(())
    }

    mod apply_all_users {
        use super::*;

        const BASE_URL_ADMIN_CREDS: &str = "/settings/providers/use-admin-credentials";

        async fn setup(apply_for_all: &str) -> Result<(TestServer, User)> {
            let (server, state) = build_server_logged_in(default_config()).await?;
            let other_user = insert_other_user(&state.mm, "josh@recipya.ca").await?;
            let admin = User::all(&state.mm).await?[0].clone();
            admin
                .configure_api_provider_with_key(
                    &mut *state.mm.pool.get().await?,
                    &state.secrets,
                    1,
                    &NonEmptyString::from_str("hello-goobye").unwrap(),
                )
                .await?;

            server
                .post(BASE_URL_ADMIN_CREDS)
                .form(&[("apply-for-all", apply_for_all)])
                .await
                .assert_status_no_content();

            Ok((server, other_user))
        }

        #[tokio::test]
        async fn test_admin_checks_apply_all_other_user_no_edit_ok() -> Result<()> {
            let (mut server, other_user) = setup("on").await?;
            login_as(&mut server, &other_user)?;

            let res = server.get(BASE_URL).await;

            res.assert_status_ok();
            assert_html(
                &res,
                &[
                    &format!(r#"<div class="py-2">{CONFIGURED_HEADING}{ADMIN_NOTICE}"#),
                    r#"<ul class="list bg-base-100 rounded-box shadow-md"><li class="list-row"><div class="text-4xl font-thin opacity-30 tabular-nums">1</div><div class="list-col-grow"><div>Anthropic</div><div class="description"><div id="provider-credentials-1" class="text-xs uppercase font-semibold opacity-60"><p>API key: *****obye</p></div></div></div></li></ul>"#,
                ],
            );
            assert_not_in_html(&res, &[UNCONFIGURED_HEADING])?;
            Ok(())
        }

        #[tokio::test]
        async fn test_admin_unchecks_apply_all_other_user_can_edit_ok() -> Result<()> {
            let (mut server, other_user) = setup("off").await?;
            login_as(&mut server, &other_user)?;

            let res = server.get(BASE_URL).await;

            res.assert_status_ok();
            assert_html(
                &res,
                &[
                    &format!(r#"<div class="py-2">{UNCONFIGURED_HEADING}"#),
                    PROVIDER_SELECT,
                    &api_key_form(1),
                    NEW_CANCEL_BUTTON,
                    NEW_SUBMIT_BUTTON,
                ],
            );
            assert_not_in_html(
                &res,
                &[
                    CONFIGURED_HEADING,
                    &format!(r#"<div class="py-2">{CONFIGURED_HEADING}{ADMIN_NOTICE}"#),
                ],
            )?;
            Ok(())
        }

        #[tokio::test]
        async fn test_admin_unaffected_by_apply_all_ok() -> Result<()> {
            let (server, _) = setup("on").await?;

            let res = server.get(BASE_URL).await;

            res.assert_status_ok();
            assert_html(
                &res,
                &[
                    APPLY_FOR_ALL_CHECKBOX,
                    CONFIGURED_HEADING,
                    ROW_NAME,
                    MASKED_CREDENTIALS,
                    EDIT_FORM,
                    EDIT_CANCEL_BUTTON,
                    EDIT_SUBMIT_BUTTON,
                    EDIT_BUTTON,
                    &delete_button(),
                ],
            );
            assert_not_in_html(&res, &[&api_key_form(1)])?;
            Ok(())
        }
    }
}
