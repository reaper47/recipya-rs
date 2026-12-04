use std::path::PathBuf;

use reqwest::{
    Method,
    header::{CONTENT_DISPOSITION, CONTENT_TYPE},
};
use uuid::Uuid;

use models::{
    download::{Download, DownloadForCreate},
    user::User,
};
use test_db::default_config;
use test_harness::{assert_must_be_logged_in, build_server_logged_in};

use crate::Result;

fn url(token: Uuid) -> String {
    format!("/download?token={token}")
}

#[tokio::test]
async fn test_must_be_logged_in_ok() -> Result<()> {
    assert_must_be_logged_in(Method::GET, &url(Uuid::new_v4())).await
}

#[tokio::test]
async fn test_token_not_found_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server.get(&url(Uuid::new_v4())).await;

    res.assert_status_not_found();
    Ok(())
}

#[tokio::test]
async fn test_download_ok() -> Result<()> {
    let (server, state) = build_server_logged_in(default_config()).await?;
    let user_id = User::all(&state.mm).await?[0].id;
    let file_path = std::env::temp_dir().join("test_export.zip");
    tokio::fs::write(&file_path, b"some zip bytes").await?;
    let token = Uuid::new_v4();
    Download::create(
        &state.mm,
        DownloadForCreate::new(user_id, token, &file_path),
    )
    .await?;

    let res = server.get(&url(token)).await;

    res.assert_status_ok();
    res.assert_header(CONTENT_TYPE, "application/zip");
    res.assert_header(
        CONTENT_DISPOSITION,
        "attachment; filename=\"test_export.zip\"",
    );
    assert!(Download::find_by_token(&state.mm, token).await?.is_none());
    assert!(!tokio::fs::try_exists(&file_path).await?);
    Ok(())
}

#[tokio::test]
async fn test_download_file_missing_on_disk_ok() -> Result<()> {
    let (server, state) = build_server_logged_in(default_config()).await?;
    let user_id = User::all(&state.mm).await?[0].id;
    let token = Uuid::new_v4();
    Download::create(
        &state.mm,
        DownloadForCreate {
            user_id,
            token,
            file_path: PathBuf::from("/tmp/nonexistent_export.zip"),
        },
    )
    .await?;

    let res = server.get(&url(token)).await;

    res.assert_status_internal_server_error();
    Ok(())
}
