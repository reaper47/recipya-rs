use config::{AutologinState, Config, States};
use test_harness::build_server_logged_in;

use crate::Result;

const BASE_URI: &str = "/";

#[tokio::test]
async fn test_get_index_redirect_to_recipes_when_autologin_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(Config {
        states: States {
            autologin: AutologinState::On,
            ..Default::default()
        },
        ..Default::default()
    })
    .await?;

    let res = server.get(BASE_URI).await;

    res.assert_status_see_other();
    res.assert_header("Location", "/recipes");
    Ok(())
}
