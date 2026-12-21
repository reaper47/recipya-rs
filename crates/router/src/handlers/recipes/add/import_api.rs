use std::pin::pin;

use axum::{Form, extract::State, response::IntoResponse};
use fluent_static::support::axum::RequestLanguage;
use futures_util::StreamExt;
use num_traits::ToPrimitive;
use reqwest::StatusCode;
use tokio::time::Instant;
use tracing::{Instrument, Span, error};
use uuid::Uuid;

use app::{message::ToastCtx, state::AppState};
use integrations::{
    Error::ApiError,
    api::{Api, Credentials},
};
use l10n::Messages;
use models::{
    Error::DuplicateEntityWithID,
    reports::{
        report::{Items, ReportForCreate},
        report_log::ReportLogForCreate,
        report_types::{API, Import, PrimaryReportType, ReportTypeFull, TertiaryReportType},
    },
    states::UserStates,
};
use support::states::AuthenticatedState;

use crate::{
    Error,
    handlers::recipes::common::{
        broadcast_import_done_toast, is_user_importing, push_recipe_in_db,
    },
    middleware::mw_auth::RequireAuth,
    schemas::recipes::ImportFromApiForm,
};

type ImportResult = Result<(i64, String, i64), (String, Option<String>, i64, Box<Error>)>;

/// Handles the importing recipes from an API endpoint.
pub async fn add_recipe_import_api_handler(
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    State(state): State<AppState>,
    Form(form): Form<ImportFromApiForm>,
) -> impl IntoResponse {
    fetch_recipes_from_api(state, form, user.id, messages);

    StatusCode::ACCEPTED.into_response()
}

fn fetch_recipes_from_api(
    state: AppState,
    form: ImportFromApiForm,
    user_id: Uuid,
    messages: Messages,
) {
    tokio::spawn(
        async move {
            let toast = ToastCtx::<AuthenticatedState>::new(&state, user_id, &messages);
            let user_states = UserStates::new(&state.mm, user_id);
            if !is_user_importing(&state, &user_states, &toast, &messages, user_id).await {
                return;
            }

            let api = form.api.to_string();
            state
                .broadcast_progress(
                    &messages.toast_recipes_preparing_import(),
                    0,
                    100,
                    true,
                    user_id,
                    &messages,
                )
                .await;

            let start_time = Instant::now();

            let db_stream = form
                .api
                .fetch_recipes_stream(&form.url, Credentials::new(form.username, form.password))
                .map(|res| {
                    let state = state.clone();
                    async move { store_fetched_recipe(&state, res, user_id).await }
                })
                .buffer_unordered(16);

            let result = Box::pin(import_recipes(
                &state, db_stream, &api, start_time, user_id, &messages,
            ))
            .await;

            let (report_logs, successes, processed) = match result {
                Ok(imported) => imported,
                Err(err) => {
                    error!(?err, ?user_id, "Failed to connect to API");
                    state.hide_broadcast(user_id, &messages).await;
                    toast.error(&messages.auth_api_connect_failed()).await;
                    return;
                }
            };

            let items = Items::from(report_logs.as_slice());
            let report = ReportForCreate::new(
                report_type_from_api(&form.api),
                report_logs,
                items,
                start_time
                    .elapsed()
                    .as_millis()
                    .to_i64()
                    .unwrap_or_default(),
                user_id,
            );

            broadcast_import_done_toast(
                &state, successes, processed, report, api, user_id, &messages,
            )
            .await;
        }
        .instrument(Span::current()),
    );
}

async fn store_fetched_recipe(
    state: &AppState,
    res: Result<(String, schema_org::Recipe, i64), (String, i64, integrations::Error)>,
    user_id: Uuid,
) -> ImportResult {
    let (id, recipe, num_recipes) = match res {
        Ok(fetched) => fetched,
        Err((id, num_recipes, err)) => {
            error!(?id, ?err, "Failed to fetch recipe with id from API");

            let err = match err {
                ApiError(cause) => Error::ApiError(cause),
                _ => Error::FailFetch,
            };

            return Err((id, None, num_recipes, Box::new(err)));
        }
    };

    let recipe_name = recipe.name.first().cloned().unwrap_or_default();

    match push_recipe_in_db(state, recipe, user_id).await {
        Ok(recipe_id) => Ok((recipe_id, recipe_name, num_recipes)),
        Err((name, err)) => {
            error!(?id, ?err, "Failed to push recipe with id to database");
            Err((id, Some(name), num_recipes, Box::new(err)))
        }
    }
}

async fn import_recipes(
    state: &AppState,
    stream: impl futures::Stream<Item = ImportResult>,
    api: &str,
    start_time: Instant,
    user_id: Uuid,
    messages: &Messages,
) -> Result<(Vec<ReportLogForCreate>, Vec<i64>, i64), Box<Error>> {
    const PROGRESS_INTERVAL: std::time::Duration = std::time::Duration::from_millis(500);
    const BATCH_SIZE: i64 = 10;

    let mut stream = pin!(stream);
    let mut total = -1;
    let mut processed = 0i64;
    let mut successes = Vec::new();
    let mut report_logs = Vec::new();
    let mut last_progress_time = Instant::now();

    while let Some(res) = stream.next().await {
        let res = match res {
            Err((_, _, _, err)) if successes.is_empty() && matches!(*err, Error::ApiError(_)) => {
                return Err(err);
            }
            res => res,
        };

        let num_recipes = match &res {
            Ok((recipe_id, _, num_recipes)) => {
                successes.push(*recipe_id);
                *num_recipes
            }
            Err((_, _, num_recipes, _)) => *num_recipes,
        };
        if total == -1 {
            total = num_recipes;
        }

        let seq_num = (processed + 1).to_i32().unwrap_or(1);
        report_logs.push(to_report_log(res, seq_num, api, start_time, messages));
        processed += 1;

        if processed % BATCH_SIZE == 0 || last_progress_time.elapsed() >= PROGRESS_INTERVAL {
            state
                .broadcast_progress(
                    &messages.toast_recipes_fetch_progress(),
                    processed,
                    total,
                    true,
                    user_id,
                    messages,
                )
                .await;
            last_progress_time = Instant::now();
        }
    }

    state
        .broadcast_progress(
            &messages.toast_recipes_fetch_progress(),
            processed,
            total,
            true,
            user_id,
            messages,
        )
        .await;

    Ok((report_logs, successes, processed))
}

fn to_report_log(
    res: ImportResult,
    seq_num: i32,
    api: &str,
    start_time: Instant,
    messages: &Messages,
) -> ReportLogForCreate {
    let exec_time_ms = start_time.elapsed().as_millis().to_i64().unwrap_or(0);

    match res {
        Ok((recipe_id, name, _)) => {
            ReportLogForCreate::success(seq_num, &name, Some(recipe_id), exec_time_ms)
        }
        Err((id, name, _, err)) => match (*err, name) {
            (Error::Model(DuplicateEntityWithID(dup_id)), Some(name)) => {
                ReportLogForCreate::warning(
                    seq_num,
                    &name,
                    Some(dup_id),
                    &messages.fetch_recipes_exists(),
                    exec_time_ms,
                )
            }
            (Error::Model(err), Some(name)) => ReportLogForCreate::error(
                seq_num,
                &name,
                None,
                "ImportApiModelFail",
                &err.to_string(),
                exec_time_ms,
            ),
            (Error::ApiError(cause), _) => {
                ReportLogForCreate::error(seq_num, api, None, "ApiError", &cause, exec_time_ms)
            }
            (err, _) => ReportLogForCreate::error(
                seq_num,
                &format!("{api} - id '{id}'"),
                None,
                &messages.fetch_recipes_failed(),
                &err.to_string(),
                exec_time_ms,
            ),
        },
    }
}

const fn report_type_from_api(api: &Api) -> ReportTypeFull<Import, API> {
    match api {
        Api::Mealie => ReportTypeFull::api(TertiaryReportType::mealie()),
        Api::Nextcloud => ReportTypeFull::api(TertiaryReportType::nextcloud()),
        Api::Tandoor => ReportTypeFull::api(TertiaryReportType::tandoor()),
        Api::Unknown => ReportTypeFull {
            primary: PrimaryReportType::<Import>::new(),
            secondary: None,
            tertiary: None,
        },
    }
}
