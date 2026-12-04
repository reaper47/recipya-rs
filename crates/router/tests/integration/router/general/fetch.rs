use reqwest::Method;

use test_db::default_config;
use test_harness::{assert_must_be_logged_in, build_server_logged_in};

use crate::Result;

fn url(target: &str) -> String {
    format!("/fetch?url={target}")
}

#[tokio::test]
async fn test_must_be_logged_in_ok() -> Result<()> {
    assert_must_be_logged_in(Method::GET, &url("https://www.example.com")).await
}

#[tokio::test]
async fn test_missing_url_param_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server.get(&url("")).await;

    res.assert_status_bad_request();
    Ok(())
}

#[tokio::test]
async fn test_invalid_url_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server.get(&url("not-a-url")).await;

    res.assert_status_bad_request();
    Ok(())
}

#[tokio::test]
async fn test_non_http_scheme_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server.get(&url("ftp://example.com/file.txt")).await;

    res.assert_status_bad_request();
    Ok(())
}

#[tokio::test]
async fn test_file_scheme_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server.get(&url("file:///etc/passwd")).await;

    res.assert_status_bad_request();
    Ok(())
}

#[tokio::test]
async fn test_loopback_ip_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server.get(&url("http://127.0.0.1/admin")).await;

    res.assert_status_bad_request();
    Ok(())
}

#[tokio::test]
async fn test_private_ip_10_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server.get(&url("http://10.0.0.1/internal")).await;

    res.assert_status_bad_request();
    Ok(())
}

#[tokio::test]
async fn test_private_ip_172_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server.get(&url("http://172.16.0.1/internal")).await;

    res.assert_status_bad_request();
    Ok(())
}

#[tokio::test]
async fn test_private_ip_192_168_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server.get(&url("http://192.168.1.1/internal")).await;

    res.assert_status_bad_request();
    Ok(())
}

#[tokio::test]
async fn test_cloud_metadata_ip_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server
        .get(&url("http://169.254.169.254/latest/meta-data"))
        .await;

    res.assert_status_bad_request();
    Ok(())
}

#[tokio::test]
async fn test_unreachable_url_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server.get(&url("http://192.0.2.1/")).await;

    res.assert_status_bad_request();
    Ok(())
}
