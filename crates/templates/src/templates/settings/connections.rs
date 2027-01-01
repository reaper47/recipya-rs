use maud::{Html, html};

use ai::provider::{
    AnyProviderCredentials, ConfiguredProviders, CredentialComponents, Provider, SupportedProvider,
    UnconfiguredProviders,
};
use l10n::Messages;
use models::settings::UserSettingDetails;

use crate::{settings::SettingsForView, templates::icons};

pub(crate) fn settings_connections(
    config: &SettingsForView,
    messages: &Messages,
    is_admin: bool,
) -> Html {
    html! {
        div #settings-connections class="p-3 overflow-y-auto hidden" {
            @if is_admin {
                (connections_email_config(messages, config))
                div class="divider m-0" {}
            }
            div #providers class="flex justify-between items-center text-sm" {
                details .w-full {
                    summary class="font-semibold cursor-default select-none" hx-get="/providers/ai" hx-target="#settings-connections-ai-providers" hx-trigger="mousedown" hx-trigger="click once"
                    hx-indicator="#spinner-connections" {
                        (messages.settings_connections_ai_providers())
                        br;
                        span class="text-xs font-normal" {
                            (messages.settings_connections_ai_providers_description())
                        }
                    }
                    div #settings-connections-ai-providers class="grid w-full" {
                        img #spinner-connections class="htmx-indicator mr-1" src="/public/img/bars.svg" alt=(messages.action_loading());
                        p class="text-sm place-self-center" {
                            (messages.action_loading())
                        }
                    }
                }
            }
        }
    }
}

fn connections_email_config(messages: &Messages, config: &SettingsForView) -> Html {
    html! {
        div #email-config class="flex justify-between items-center text-sm" {
            details .w-full {
                summary class="font-semibold cursor-default select-none" {
                    (messages.email_configuration_title())
                    br;
                    span class="text-xs font-normal" {
                        (messages.email_configuration_description())
                    }
                }
                div .pt-2 {
                    div class="overflow-x-auto" {
                        table class="table table-xs" {
                            thead {
                                tr {
                                    th {}
                                    th { (messages.column_setting()) }
                                    th { (messages.column_environment()) }
                                    th { (messages.column_value()) }
                                }
                            }
                            tbody {
                                @for (setting, env, value) in [
                                    (messages.email_configuration_host(), "SMTP_HOST", &config.email.host),
                                    (messages.email_configuration_from(), "SMTP_FROM_EMAIL", &config.email.email_admin),
                                    (messages.email_configuration_username(), "SMTP_USERNAME", &config.email.username),
                                    (messages.email_configuration_password(), "SMTP_PASSWORD", &"Not displayed".to_string()),
                                ] {
                                    tr {
                                        th { }
                                        td { (setting) }
                                        td { (env) }
                                        td { (value) }
                                    }
                                }
                            }
                        }
                    }
                    p class="pt-2 text-xs text-center" {
                        (messages.settings_general_no_edit_runtime())
                    }
                }
            }
            @if config.email.is_connected {
                div class="float-right self-baseline" title=(messages.settings_connections_established()) {
                    (icons::check_circle())
                }
            } @else {
                div class="float-right self-baseline" title=(messages.settings_connections_no_connection()) {
                    (icons::x_circle())
                }
            }
        }
    }
}

/// Renders the configured and unconfigured lists of AI providers.
pub fn render_ai_providers_config(
    messages: &Messages,
    configured: &ConfiguredProviders,
    unconfigured: UnconfiguredProviders,
    is_admin: bool,
    settings: &UserSettingDetails,
) -> Html {
    html! {
        @if !configured.is_empty() {
            (configured_providers(messages, configured, is_admin, settings))
        }

        @if !unconfigured.is_empty() && (is_admin || !settings.provider.uses_shared_credentials) {
            (unconfigured_providers(messages, unconfigured))
        }
    }
}

fn configured_providers(
    messages: &Messages,
    configured: &ConfiguredProviders,
    is_admin: bool,
    settings: &UserSettingDetails,
) -> Html {
    html! {
        div .py-2 {
            p class="font-semibold pb-2" {
                (messages.settings_connections_ai_providers_select_configured())
            }
            @if is_admin {
                label class="flex justify-between items-center text-sm mt-3 pb-2" for="settings-connections-apply-for-all" {
                    div {
                        span .font-semibold {
                            (messages.apply_for_all_users())
                        }
                        br;
                        span .text-xs {
                            (messages.apply_for_all_users_description_ai_providers())
                        }
                    }
                    @if is_admin {
                        input type="checkbox" name="apply-for-all" #settings-connections-apply-for-all .checkbox
                          checked[settings.provider.users_depend_for_credentials]
                          hx-post="/settings/providers/use-admin-credentials"
                          hx-trigger="click";
                    }
                }
            } @else {
                p .text-sm {
                    (messages.use_admin_credentials_for_providers())
                }
            }
            ul class="list bg-base-100 rounded-box shadow-md" {
                @for (idx, (provider, credentials)) in configured.iter().enumerate() {
                    @let id = provider.id();
                    li class="list-row" {
                        div class="text-4xl font-thin opacity-30 tabular-nums" { (idx + 1) }
                        div class="list-col-grow" {
                            div { (provider.name()) }
                            div .description {
                                @match credentials {
                                    AnyProviderCredentials::ApiKeyOnly(credentials) => {
                                        (render_provider_credentials_key_only(messages, id, &credentials.api_key.as_ref().unwrap().key_hint))
                                    },
                                    AnyProviderCredentials::EndpointOnly(credentials) => {
                                        (render_provider_credentials_endpoint_only(messages, id, credentials.endpoint.as_deref().unwrap_or_default()))
                                    },
                                    AnyProviderCredentials::ApiKeyAndEndpoint(credentials) => {
                                        (render_provider_credentials_key_and_endpoint(messages, id, &credentials.api_key.as_ref().unwrap().key_hint, credentials.endpoint.as_deref().unwrap_or_default()))
                                    },
                                }
                            }
                        }
                        @if is_admin || !settings.provider.uses_shared_credentials {
                            div class="form-container w-full hidden p-0" {
                                form hx-put={ "/settings/providers/api-keys/" (id) }
                                    hx-target="previous div.description"
                                    hx-target={ "#provider-credentials-" (id) }
                                    hx-on::after-request="if (event.detail.successful) cancelConfigureProvider(event)" {
                                    input type="hidden" name="provider-id" value=(id);
                                    (anyprovider_to_html(messages, credentials))
                                }
                            }
                            (configured_provider_actions(messages, provider))
                        }
                    }
                }
            }
        }
    }
}

fn anyprovider_to_html(messages: &Messages, credentials: &AnyProviderCredentials) -> Html {
    html! {
        @match credentials {
            AnyProviderCredentials::ApiKeyOnly(credentials) => {
                fieldset class="fieldset" {
                    legend class="fieldset-legend" {
                        (messages.api_key())
                    }
                    input required type="password" class="input input-sm rounded border p-2" name="key" placeholder=(messages.api_key()) value=(credentials.api_key.as_ref().unwrap().key_hint) autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other";
                }
            },
            AnyProviderCredentials::EndpointOnly(credentials) => {
                fieldset class="fieldset" {
                    legend class="fieldset-legend" {
                        (messages.endpoint_url())
                    }
                    input required type="text" class="input input-sm rounded border p-2" name="endpoint" placeholder=(messages.endpoint_url()) value=(credentials.endpoint.as_deref().unwrap()) autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other";
                }
            },
            AnyProviderCredentials::ApiKeyAndEndpoint(credentials) => {
                fieldset class="fieldset" {
                    legend class="fieldset-legend" {
                        (messages.api_key())
                    }
                    input required type="password" class="input input-sm rounded border p-2" name="key" placeholder=(messages.api_key()) value=(&credentials.api_key.as_ref().unwrap().key_hint.as_str()) autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other";
                }
                fieldset class="fieldset" {
                    legend class="fieldset-legend" {
                        (messages.endpoint_url())
                    }
                    input required type="text" class="input input-sm rounded border p-2" name="endpoint" placeholder=(messages.endpoint_url()) value=(credentials.endpoint.as_deref().unwrap()) autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other";
                }
            },
        }
        div class="join join-vertical pt-1 float-right lg:join-horizontal" {
            button type="button" class="btn btn-sm btn-error join-item" onclick="cancelConfigureProvider(event)" {
                (icons::x_mark())
            }
            button type="submit" class="btn btn-sm btn-success join-item" {
                (icons::check())
            }
        }
    }
}

/// Lists the provider's credentials (key only).
pub fn render_provider_credentials_key_only(messages: &Messages, id: i64, key: &str) -> Html {
    html! {
        div id={ "provider-credentials-" (id) } class="text-xs uppercase font-semibold opacity-60" {
             p { (messages.api_key()) ": *****" (key) }
        }
    }
}

/// Lists the provider's credentials (endpoint only).
pub fn render_provider_credentials_endpoint_only(
    messages: &Messages,
    id: i64,
    endpoint: &str,
) -> Html {
    html! {
        div id={ "provider-credentials-" (id) } class="text-xs uppercase font-semibold opacity-60" {
             p { (messages.endpoint_url()) ": " (endpoint) }
        }
    }
}

/// Lists the provider's credentials.
pub fn render_provider_credentials_key_and_endpoint(
    messages: &Messages,
    id: i64,
    key: &str,
    endpoint: &str,
) -> Html {
    html! {
        div id={ "provider-credentials-" (id) } class="text-xs uppercase font-semibold opacity-60" {
            p { (messages.api_key()) ": *****" (key) }
            p { (messages.endpoint_url()) ": " (endpoint) }
        }
    }
}

fn configured_provider_actions(messages: &Messages, provider: &Provider) -> Html {
    html! {
        div {
            button class="btn btn-square btn-ghost" title=(messages.action_edit()) onclick="editConfiguredProvider(event)" {
                (icons::pencil(false))
            }
            button class="btn btn-square btn-ghost" title=(messages.settings_connections_test()) onclick={ "testConnectionConfiguredProvider(event, " (provider.id()) ")" } {
                (icons::arrow_path())
            }
            button class="btn btn-square btn-ghost"
                title=(messages.action_delete())
                hx-confirm=(messages.settings_connections_delete_provider_confirm(provider.name().to_string()))
                hx-delete={ "/settings/providers/api-keys/" (provider.id()) }
                hx-target="#settings-connections-ai-providers" {
                (icons::trash())
            }
        }
    }
}

fn unconfigured_providers(messages: &Messages, unconfigured: UnconfiguredProviders) -> Html {
    html! {
        div class="py-2" {
            p class="font-semibold pb-2" {
                (messages.settings_connections_ai_providers_select_unconfigured())
            }
            div class="grid grid-cols-3 gap-2" {
                select #ai-provider-type name="type" class="select select-sm w-fit col-span-1" onchange="switchAiProviderConfig(event)" {
                    option value="" disabled selected { "Please choose a provider" }
                    @for c in &unconfigured {
                        option value={ "provider-" (c.id()) } { (c.name()) }
                    }
                }
                div class="col-span-2 flex gap-1" {
                    @for c in unconfigured {
                        @let id = format!("provider-{}", c.id());
                        form id={ (id) "-form" } class="w-full hidden" data-provider=(id) hx-post="/settings/providers/api-keys" hx-target="#settings-connections-ai-providers" {
                            input type="hidden" name="provider-id" value=(c.id());
                            @match c.credential_components() {
                                CredentialComponents::ApiKeyOnly => {
                                    input required type="password" class="input input-sm rounded border p-2" name="key" placeholder=(messages.api_key()) autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other";
                                },
                                CredentialComponents::EndpointOnly => {
                                    input required type="text" class="input input-sm rounded border p-2" name="endpoint" placeholder=(messages.endpoint_url()) autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other";
                                },
                                CredentialComponents::ApiKeyAndEndpoint => {
                                    input required type="password" class="input input-sm rounded border p-2 mb-1" name="key" placeholder=(messages.api_key()) autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other";
                                    input required type="text" class="input input-sm rounded border p-2" name="endpoint" placeholder=(messages.endpoint_url()) autocomplete="off" data-1p-ignore data-bwignore data-lpignore="true" data-form-type="other";
                                },
                            }
                            p .pt-2 {
                                @match c.name() {
                                    SupportedProvider::Anthropic => (Html::from_already_escaped(messages.where_to_fetch_anthropic_credentials().to_string())),
                                    SupportedProvider::DeepSeek => (Html::from_already_escaped(messages.where_to_fetch_deepseek_credentials().to_string())),
                                    SupportedProvider::Fireworks => (Html::from_already_escaped(messages.where_to_fetch_fireworks_credentials().to_string())),
                                    SupportedProvider::Gemini => (Html::from_already_escaped(messages.where_to_fetch_gemini_credentials().to_string())),
                                    SupportedProvider::GitHubCopilot => (Html::from_already_escaped(messages.where_to_fetch_githubcopilot_credentials().to_string())),
                                    SupportedProvider::LlamaCpp |
                                    SupportedProvider::Ollama |
                                    SupportedProvider::Omlx => {},
                                    SupportedProvider::OllamaCloud => (Html::from_already_escaped(messages.where_to_fetch_ollamacloud_credentials().to_string())),
                                    SupportedProvider::OpenAI => (Html::from_already_escaped(messages.where_to_fetch_openai_credentials().to_string())),
                                    SupportedProvider::Together => (Html::from_already_escaped(messages.where_to_fetch_together_credentials().to_string())),
                                    SupportedProvider::Xai => (Html::from_already_escaped(messages.where_to_fetch_xai_credentials().to_string())),
                                }
                            }
                        }
                    }
                    button class="hidden btn btn-sm btn-outline btn-error" onclick="cancelSwitchAiProviderConfig(event)" {
                        (icons::x_mark())
                    }
                    button class="hidden btn btn-sm btn-outline btn-primary" onclick="submitNewAiProviderConfig(event)" {
                        (icons::check())
                    }
                }
            }
        }
    }
}
