use reqwest::Method;

use test_db::default_config;
use test_harness::{assert_must_be_logged_in, build_server_logged_in};

use crate::Result;

const BASE_URI: &str = "/user-initials";

#[tokio::test]
async fn test_get_user_initials_must_be_logged_in_ok() -> Result<()> {
    assert_must_be_logged_in(Method::GET, BASE_URI).await
}

#[tokio::test]
async fn test_get_user_initials_logged_in_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server.get(BASE_URI).await;

    res.assert_status_ok();
    pretty_assertions::assert_eq!(res.text(), "T");
    Ok(())
}
