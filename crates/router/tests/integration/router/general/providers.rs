use reqwest::{Method, StatusCode};
use url::Url;

use models::{
    ai::{AnyProviderCredentials, ProviderCategory},
    types::NonEmptyString,
    user::User,
};
use router::schemas::settings::ProviderCredentialsForm;
use test_db::default_config;
use test_harness::{
    assert_html, assert_must_be_logged_in, assert_not_in_html, assert_sse_message,
    build_server_logged_in, build_server_sse,
};

use crate::{FSI, PDI, Result};

const ANTHROPIC_API_KEY: &str = "sk-ant-api03-AbCdEfGhIjKlMnOpQrStUvWxYz0123456789_-AbCdEfGhIjKlMnOpQrStUvWxYz0123456789_-AbCdEfGhIjKlMnOpQ-XXXXXXXX";

mod ai {
    use super::*;

    const BASE_URL: &str = "/providers/ai";

    #[tokio::test]
    async fn test_get_ai_providers_must_be_logged_in_ok() -> Result<()> {
        assert_must_be_logged_in(Method::GET, BASE_URL).await
    }

    #[tokio::test]
    async fn test_fetch_ai_providers_none_configured_ok() -> Result<()> {
        let (server, _) = build_server_logged_in(default_config()).await?;

        let res = server.get(BASE_URL).await;

        res.assert_status_ok();
        assert_html(
            &res,
            &[
                // Heading
                r#"<p class="font-semibold pb-2">Unconfigured providers</p>"#,
                // Provider dropdown
                r#"<select id="ai-provider-type" name="type" class="select select-sm w-fit col-span-1" onchange="switchAiProviderConfig(event)"><option value="" disabled selected>Please choose a provider</option><option value="provider-1">Anthropic</option><option value="provider-2">DeepSeek</option><option value="provider-3">Fireworks</option><option value="provider-4">Gemini</option><option value="provider-5">GitHub Copilot</option><option value="provider-6">llama.cpp</option><option value="provider-7">Ollama</option><option value="provider-8">Ollama Cloud</option><option value="provider-9">OMLX</option><option value="provider-10">OpenAI</option><option value="provider-11">Together</option><option value="provider-12">xAI</option></select>"#,
                // Anthropic (API key)
                r##"<form id="provider-1-form" class="w-full hidden" data-provider="provider-1" hx-post="/providers/api-keys" hx-target="#settings-connections-ai-providers"><input type="hidden" name="provider-id" value="1"><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></form>"##,
                // DeepSeek (API key)
                r##"<form id="provider-2-form" class="w-full hidden" data-provider="provider-2" hx-post="/providers/api-keys" hx-target="#settings-connections-ai-providers"><input type="hidden" name="provider-id" value="2"><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></form>"##,
                // Fireworks (API key)
                r##"<form id="provider-3-form" class="w-full hidden" data-provider="provider-3" hx-post="/providers/api-keys" hx-target="#settings-connections-ai-providers"><input type="hidden" name="provider-id" value="3"><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></form>"##,
                // Gemini (API key)
                r##"<form id="provider-4-form" class="w-full hidden" data-provider="provider-4" hx-post="/providers/api-keys" hx-target="#settings-connections-ai-providers"><input type="hidden" name="provider-id" value="4"><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></form>"##,
                // GitHub Copilot (API key)
                r##"<form id="provider-5-form" class="w-full hidden" data-provider="provider-5" hx-post="/providers/api-keys" hx-target="#settings-connections-ai-providers"><input type="hidden" name="provider-id" value="5"><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></form>"##,
                // llama.cpp (endpoint)
                r##"<form id="provider-6-form" class="w-full hidden" data-provider="provider-6" hx-post="/providers/api-keys" hx-target="#settings-connections-ai-providers"><input type="hidden" name="provider-id" value="6"><input required type="text" class="input input-sm rounded border p-2" name="endpoint" placeholder="Endpoint URL" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></form>"##,
                // Ollama (endpoint)
                r##"<form id="provider-7-form" class="w-full hidden" data-provider="provider-7" hx-post="/providers/api-keys" hx-target="#settings-connections-ai-providers"><input type="hidden" name="provider-id" value="7"><input required type="text" class="input input-sm rounded border p-2" name="endpoint" placeholder="Endpoint URL" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></form>"##,
                // Ollama Cloud (API key)
                r##"<form id="provider-8-form" class="w-full hidden" data-provider="provider-8" hx-post="/providers/api-keys" hx-target="#settings-connections-ai-providers"><input type="hidden" name="provider-id" value="8"><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></form>"##,
                // OMLX (API key + endpoint)
                r##"<form id="provider-9-form" class="w-full hidden" data-provider="provider-9" hx-post="/providers/api-keys" hx-target="#settings-connections-ai-providers"><input type="hidden" name="provider-id" value="9"><input required type="password" class="input input-sm rounded border p-2 mb-1" name="key" placeholder="API key" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"><input required type="text" class="input input-sm rounded border p-2" name="endpoint" placeholder="Endpoint URL" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></form>"##,
                // OpenAI (API key)
                r##"<form id="provider-10-form" class="w-full hidden" data-provider="provider-10" hx-post="/providers/api-keys" hx-target="#settings-connections-ai-providers"><input type="hidden" name="provider-id" value="10"><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></form>"##,
                // Together (API key)
                r##"<form id="provider-11-form" class="w-full hidden" data-provider="provider-11" hx-post="/providers/api-keys" hx-target="#settings-connections-ai-providers"><input type="hidden" name="provider-id" value="11"><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></form>"##,
                // xAI (API key)
                r##"<form id="provider-12-form" class="w-full hidden" data-provider="provider-12" hx-post="/providers/api-keys" hx-target="#settings-connections-ai-providers"><input type="hidden" name="provider-id" value="12"><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></form>"##,
                // Cancel button
                r#"<button class="hidden btn btn-sm btn-outline btn-error" onclick="cancelSwitchAiProviderConfig(event)"><svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path></svg></button>"#,
                // Submit button
                r#"<button class="hidden btn btn-sm btn-outline btn-primary" onclick="submitNewAiProviderConfig(event)"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m4.5 12.75 6 6 9-13.5"></svg></button>"#,
            ],
        );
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
            &NonEmptyString::try_from("hello-goobye").unwrap(),
        )
        .await?;

        let res = server.get(BASE_URL).await;

        res.assert_status_ok();
        assert_html(
            &res,
            &[
                // Configured providers: heading
                r##"<p class="font-semibold pb-2">Configured providers</p>"##,
                // Configured providers: row index and name
                r##"<div class="text-4xl font-thin opacity-30 tabular-nums">1</div><div class="list-col-grow"><div>Anthropic</div>"##,
                // Configured providers: masked credentials
                r##"<div class="description"><div id="provider-credentials-1" class="text-xs uppercase font-semibold opacity-60"><p>API key: *****obye</p></div></div>"##,
                // Configured providers: edit form
                r##"<div class="form-container w-full hidden p-0"><form hx-put="/providers/api-keys/1" hx-target="previous div.description" hx-target="#provider-credentials-1" hx-on::after-request="if (event.detail.successful) cancelConfigureProvider(event)"><input type="hidden" name="provider-id" value="1"><fieldset class="fieldset"><legend class="fieldset-legend">API key</legend><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" value="obye" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></fieldset>"##,
                // Configured providers: edit form cancel button
                r##"<button type="button" class="btn btn-sm btn-error join-item" onclick="cancelConfigureProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path></svg></button>"##,
                // Configured providers: edit form submit button
                r##"<button type="submit" class="btn btn-sm btn-success join-item"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m4.5 12.75 6 6 9-13.5"></svg></button>"##,
                // Configured providers: test connection button
                r##"<button type="button" class="btn btn-square btn-ghost" title="Test connection" hx-get="/integrations/test-connection?api=azure-di" hx-swap="none"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0 3.181 3.183a8.25 8.25 0 0 0 13.803-3.7M4.031 9.865a8.25 8.25 0 0 1 13.803-3.7l3.181 3.182m0-4.991v4.99"></path></svg></button>"##,
                // Configured providers: edit button
                r##"<button class="btn btn-square btn-ghost" title="Edit" onclick="editConfiguredProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="size-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15.232 5.232l3.536 3.536m-2.036-5.036a2.5 2.5 0 113.536 3.536L6.5 21.036H3v-3.572L16.732 3.732z"></path></svg></button>"##,
                // Configured providers: delete button
                &format!(
                    r##"<button class="btn btn-square btn-ghost" title="Delete" hx-confirm="Are you sure you want to delete the '{FSI}Anthropic{PDI}' provider?" hx-delete="/providers/api-keys/1" hx-target="#settings-connections-ai-providers"><svg xmlns="http://www.w3.org/2000/svg" class="size-6 hover:text-red-600" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m14.74 9-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 0 1-2.244 2.077H8.084a2.25 2.25 0 0 1-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 0 0-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 0 1 3.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 0 0-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 0 0-7.5 0"></path></svg></button>"##
                ),
            ],
        );
        assert_not_in_html(
            &res,
            &[
                // Anthropic (API key)
                r##"<form id="provider-1-form" class="w-full hidden" data-provider="provider-1" hx-post="/providers/api-keys" hx-target="#settings-connections-ai-providers"><input type="hidden" name="provider-id" value="1"><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></form>"##,
            ],
        )?;
        Ok(())
    }
}

mod api_keys {
    use super::*;

    const BASE_URL: &str = "/providers/api-keys";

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
                r##"<p class="font-semibold pb-2">Configured providers</p>"##,
                // Configured providers: row index and name
                r##"<div class="text-4xl font-thin opacity-30 tabular-nums">1</div><div class="list-col-grow"><div>Anthropic</div>"##,
                // Configured providers: masked credentials
                r##"<div class="description"><div id="provider-credentials-1" class="text-xs uppercase font-semibold opacity-60"><p>API key: *****XXXX</p></div></div>"##,
                // Configured providers: edit form
                r##"<div class="form-container w-full hidden p-0"><form hx-put="/providers/api-keys/1" hx-target="previous div.description" hx-target="#provider-credentials-1" hx-on::after-request="if (event.detail.successful) cancelConfigureProvider(event)"><input type="hidden" name="provider-id" value="1"><fieldset class="fieldset"><legend class="fieldset-legend">API key</legend><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" value="XXXX" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></fieldset>"##,
                // Configured providers: edit form cancel button
                r##"<button type="button" class="btn btn-sm btn-error join-item" onclick="cancelConfigureProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path></svg></button>"##,
                // Configured providers: edit form submit button
                r##"<button type="submit" class="btn btn-sm btn-success join-item"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m4.5 12.75 6 6 9-13.5"></svg></button>"##,
                // Configured providers: test connection button
                r##"<button type="button" class="btn btn-square btn-ghost" title="Test connection" hx-get="/integrations/test-connection?api=azure-di" hx-swap="none"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0 3.181 3.183a8.25 8.25 0 0 0 13.803-3.7M4.031 9.865a8.25 8.25 0 0 1 13.803-3.7l3.181 3.182m0-4.991v4.99"></path></svg></button>"##,
                // Configured providers: edit button
                r##"<button class="btn btn-square btn-ghost" title="Edit" onclick="editConfiguredProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="size-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15.232 5.232l3.536 3.536m-2.036-5.036a2.5 2.5 0 113.536 3.536L6.5 21.036H3v-3.572L16.732 3.732z"></path></svg></button>"##,
                // Configured providers: delete button
                &format!(
                    r##"<button class="btn btn-square btn-ghost" title="Delete" hx-confirm="Are you sure you want to delete the '{FSI}Anthropic{PDI}' provider?" hx-delete="/providers/api-keys/1" hx-target="#settings-connections-ai-providers"><svg xmlns="http://www.w3.org/2000/svg" class="size-6 hover:text-red-600" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m14.74 9-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 0 1-2.244 2.077H8.084a2.25 2.25 0 0 1-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 0 0-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 0 1 3.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 0 0-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 0 0-7.5 0"></path></svg></button>"##
                ),
            ],
        );
        Ok(())
    }

    #[tokio::test]
    async fn test_post_new_endpoint_only_ok() -> Result<()> {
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
                r##"<p class="font-semibold pb-2">Configured providers</p>"##,
                // Configured providers: row index and name
                r##"<div class="text-4xl font-thin opacity-30 tabular-nums">1</div><div class="list-col-grow"><div>Anthropic</div>"##,
                // Configured providers: credentials
                r##"<div class="description"><div id="provider-credentials-1" class="text-xs uppercase font-semibold opacity-60"><p>Endpoint URL: http://localhost:11434/</p></div></div>"##,
                // Configured providers: edit form
                r##"<div class="form-container w-full hidden p-0"><form hx-put="/providers/api-keys/1" hx-target="previous div.description" hx-target="#provider-credentials-1" hx-on::after-request="if (event.detail.successful) cancelConfigureProvider(event)"><input type="hidden" name="provider-id" value="1"><fieldset class="fieldset"><legend class="fieldset-legend">Endpoint URL</legend><input required type="text" class="input input-sm rounded border p-2" name="endpoint" placeholder="Endpoint URL" value="http://localhost:11434/" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></fieldset>"##,
                // Configured providers: edit form cancel button
                r##"<button type="button" class="btn btn-sm btn-error join-item" onclick="cancelConfigureProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path></svg></button>"##,
                // Configured providers: edit form submit button
                r##"<button type="submit" class="btn btn-sm btn-success join-item"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m4.5 12.75 6 6 9-13.5"></svg></button>"##,
                // Configured providers: test connection button
                r##"<button type="button" class="btn btn-square btn-ghost" title="Test connection" hx-get="/integrations/test-connection?api=azure-di" hx-swap="none"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0 3.181 3.183a8.25 8.25 0 0 0 13.803-3.7M4.031 9.865a8.25 8.25 0 0 1 13.803-3.7l3.181 3.182m0-4.991v4.99"></path></svg></button>"##,
                // Configured providers: edit button
                r##"<button class="btn btn-square btn-ghost" title="Edit" onclick="editConfiguredProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="size-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15.232 5.232l3.536 3.536m-2.036-5.036a2.5 2.5 0 113.536 3.536L6.5 21.036H3v-3.572L16.732 3.732z"></path></svg></button>"##,
                // Configured providers: delete button
                &format!(
                    r##"<button class="btn btn-square btn-ghost" title="Delete" hx-confirm="Are you sure you want to delete the '{FSI}Anthropic{PDI}' provider?" hx-delete="/providers/api-keys/1" hx-target="#settings-connections-ai-providers"><svg xmlns="http://www.w3.org/2000/svg" class="size-6 hover:text-red-600" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m14.74 9-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 0 1-2.244 2.077H8.084a2.25 2.25 0 0 1-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 0 0-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 0 1 3.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 0 0-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 0 0-7.5 0"></path></svg></button>"##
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
                r##"<p class="font-semibold pb-2">Configured providers</p>"##,
                // Configured providers: row index and name
                r##"<div class="text-4xl font-thin opacity-30 tabular-nums">1</div><div class="list-col-grow"><div>Anthropic</div>"##,
                // Configured providers: credentials (API key and endpoint)
                r##"<div class="description"><div id="provider-credentials-1" class="text-xs uppercase font-semibold opacity-60"><p>API key: *****XXXX</p><p>Endpoint URL: http://localhost:11434/</p></div></div>"##,
                // Configured providers: edit form (API key and endpoint fields)
                r##"<div class="form-container w-full hidden p-0"><form hx-put="/providers/api-keys/1" hx-target="previous div.description" hx-target="#provider-credentials-1" hx-on::after-request="if (event.detail.successful) cancelConfigureProvider(event)"><input type="hidden" name="provider-id" value="1"><fieldset class="fieldset"><legend class="fieldset-legend">API key</legend><input required type="password" class="input input-sm rounded border p-2" name="key" placeholder="API key" value="XXXX" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></fieldset><fieldset class="fieldset"><legend class="fieldset-legend">Endpoint URL</legend><input required type="text" class="input input-sm rounded border p-2" name="endpoint" placeholder="Endpoint URL" value="http://localhost:11434/" autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other"></fieldset>"##,
                // Configured providers: edit form cancel button
                r##"<button type="button" class="btn btn-sm btn-error join-item" onclick="cancelConfigureProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path></svg></button>"##,
                // Configured providers: edit form submit button
                r##"<button type="submit" class="btn btn-sm btn-success join-item"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m4.5 12.75 6 6 9-13.5"></svg></button>"##,
                // Configured providers: test connection button
                r##"<button type="button" class="btn btn-square btn-ghost" title="Test connection" hx-get="/integrations/test-connection?api=azure-di" hx-swap="none"><svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0 3.181 3.183a8.25 8.25 0 0 0 13.803-3.7M4.031 9.865a8.25 8.25 0 0 1 13.803-3.7l3.181 3.182m0-4.991v4.99"></path></svg></button>"##,
                // Configured providers: edit button
                r##"<button class="btn btn-square btn-ghost" title="Edit" onclick="editConfiguredProvider(event)"><svg xmlns="http://www.w3.org/2000/svg" class="size-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15.232 5.232l3.536 3.536m-2.036-5.036a2.5 2.5 0 113.536 3.536L6.5 21.036H3v-3.572L16.732 3.732z"></path></svg></button>"##,
                // Configured providers: delete button
                &format!(
                    r##"<button class="btn btn-square btn-ghost" title="Delete" hx-confirm="Are you sure you want to delete the '{FSI}Anthropic{PDI}' provider?" hx-delete="/providers/api-keys/1" hx-target="#settings-connections-ai-providers"><svg xmlns="http://www.w3.org/2000/svg" class="size-6 hover:text-red-600" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-6"><path stroke-linecap="round" stroke-linejoin="round" d="m14.74 9-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 0 1-2.244 2.077H8.084a2.25 2.25 0 0 1-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 0 0-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 0 1 3.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 0 0-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 0 0-7.5 0"></path></svg></button>"##
                ),
            ],
        );
        Ok(())
    }
}

mod api_key {
    use super::*;

    fn url(provider_id: i64) -> String {
        format!("/providers/api-keys/{provider_id}")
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
        user.configure_api_provider_with_key(&mut *mm.pool.get().await?, &state.secrets, 1, &key)
            .await?;
        let num_before = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;

        let res = server.delete(&url(99)).await;

        res.assert_status_ok();
        assert_sse_message(&mut ws_server, r#"{"notification":{"type":"toast","message":"Provider has been deleted.","status":"alert-info","title":"Success"}}"#).await;
        let num_after = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;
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
        user.configure_api_provider_with_key(&mut *mm.pool.get().await?, &state.secrets, 1, &key)
            .await?;
        let num_before = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;

        let res = server.delete(&url(1)).await;

        res.assert_status_ok();
        assert_sse_message(&mut ws_server, r#"{"notification":{"type":"toast","message":"Provider has been deleted.","status":"alert-info","title":"Success"}}"#).await;
        let num_after = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;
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
        user.configure_api_provider_with_key(&mut *mm.pool.get().await?, &state.secrets, 1, &key)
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
        let (mut configured, _) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;
        let first = configured.pop_first().unwrap();
        let AnyProviderCredentials::ApiKeyOnly(creds) = first.1 else {
            panic!("must have api key");
        };
        assert!(creds.api_key.as_deref().unwrap().ends_with("dbye"));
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
        let (mut configured, _) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;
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
        user.configure_api_provider_with_key(&mut *mm.pool.get().await?, &state.secrets, 1, &key)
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
        let (mut configured, _) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;
        let first = configured.pop_first().unwrap();
        let AnyProviderCredentials::ApiKeyAndEndpoint(creds) = first.1 else {
            panic!("must have a key and endpoint");
        };
        assert!(creds.api_key.as_deref().unwrap().ends_with("dbye"));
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
