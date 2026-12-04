use std::{error::Error, sync::Arc};

use tokio::sync::RwLock;

use crate::{Config, send_notification};

pub async fn get_previous_release_id(
    state: &Arc<RwLock<serde_json::Value>>,
    release_name: &String,
) -> String {
    let previous_id = {
        let state = state.read().await;
        state
            .get(&release_name)
            .and_then(|v| v.as_str())
            .map(String::from)
    };
    match previous_id {
        Some(previous_id) => previous_id,
        _ => {
            println!("No previous release found for {}.", release_name);
            //If we have no previous id we default to an empty String
            "".to_string()
        }
    }
}

pub async fn debrief_handle_release(
    state: &Arc<RwLock<serde_json::Value>>,
    config: &Arc<Config>,
    release_name: &String,
    current_id: &String,
    message: &String,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let previous_id = get_previous_release_id(state, release_name).await;

    //                               \/ If we did not have a previous id we ignore
    let is_new_release = *previous_id != *current_id;
    if !is_new_release {
        println!(
            "No new release for {}. prev: {} curr: {}",
            release_name, previous_id, current_id,
        );
        return Ok(());
    }
    if is_new_release && previous_id != "" {
        println!(
            "New release found for {}! prev: {} curr: {}",
            &release_name, previous_id, current_id,
        );
        let title = format!("New release: {}", &release_name);
        send_notification(&config, &title, &message)
            .await
            .expect("Failed to send Gotify Message")
    }

    {
        let mut state = state.write().await;
        state[&release_name] = serde_json::Value::String(current_id.clone());
    }
    Ok(())
}

#[cfg(test)]
mod tests {

    use crate::GotifyMessageBody;

    use super::*;
    use serde_json::json;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{body_json_schema, method, path, query_param},
    };

    #[tokio::test]
    async fn prepare_handles_empty_release() {
        let state = Arc::new(RwLock::new(json!(
            {"present_name": "present_id:1.0.0"}
        )));
        let result = get_previous_release_id(&state, &"not_present_name".to_string()).await;
        assert_eq!(result, "");
    }

    #[tokio::test]
    async fn prepare_handles_present_release() {
        let state = Arc::new(RwLock::new(json!(
            {"present_name": "present_id:1.0.0"}
        )));
        let result = get_previous_release_id(&state, &"present_name".to_string()).await;
        assert_eq!(result, "present_id:1.0.0");
    }

    async fn expect_gotify_notification(mock_server: &MockServer, expect: Option<u64>) {
        Mock::given(method("POST"))
            .and(path("/message"))
            .and(query_param("token", "test_token"))
            .and(body_json_schema::<GotifyMessageBody>)
            .respond_with(ResponseTemplate::new(200))
            .expect(expect.unwrap_or(1))
            .mount(&mock_server)
            .await;
    }

    #[tokio::test]
    async fn debrief_handles_new_release() {
        let mock_server = MockServer::start().await;
        expect_gotify_notification(&mock_server, None).await;

        let config = Arc::new({
            let mut inner_config = Config::default();
            inner_config.gotify_url = mock_server.uri();
            inner_config.gotify_token = "test_token".to_string();
            inner_config
        });

        let state = Arc::new(RwLock::new(json!(
            {"present_name": "present_id:1.0.0"}
        )));

        debrief_handle_release(
            &state,
            &config,
            &"present_name".to_string(),
            &"present_id:1.0.1".to_string(),
            &"Test".to_string(),
        )
        .await
        .expect("This to work due to the mockserver");

        mock_server.verify().await;

        let temp_state = state.read().await;

        let written_state_id = temp_state
            .get("present_name")
            .expect("present_name should be present in state as what is being tested")
            .as_str()
            .expect("present_name should be a string as what is being tested");
        assert_eq!(written_state_id, "present_id:1.0.1");
    }

    #[tokio::test]
    async fn debrief_handles_empty_release() {
        let mock_server = MockServer::start().await;
        expect_gotify_notification(&mock_server, Some(0)).await;

        let config = Arc::new({
            let mut inner_config = Config::default();
            inner_config.gotify_url = mock_server.uri();
            inner_config.gotify_token = "test_token".to_string();
            inner_config
        });

        let state = Arc::new(RwLock::new(json!({})));

        debrief_handle_release(
            &state,
            &config,
            &"present_name".to_string(),
            &"present_id:1.0.0".to_string(),
            &"Test".to_string(),
        )
        .await
        .expect("This to work due to the mockserver");

        mock_server.verify().await;

        let temp_state = state.read().await;

        let written_state_id = temp_state
            .get("present_name")
            .expect("present_name should be present in state as what is being tested")
            .as_str()
            .expect("present_name should be a string as what is being tested");
        assert_eq!(written_state_id, "present_id:1.0.0");
    }
    #[tokio::test]
    async fn debrief_handles_same_release() {
        let mock_server = MockServer::start().await;
        expect_gotify_notification(&mock_server, Some(0)).await;

        let config = Arc::new({
            let mut inner_config = Config::default();
            inner_config.gotify_url = mock_server.uri();
            inner_config.gotify_token = "test_token".to_string();
            inner_config
        });

        let state = Arc::new(RwLock::new(json!(
            {"present_name": "present_id:1.0.0"}
        )));

        debrief_handle_release(
            &state,
            &config,
            &"present_name".to_string(),
            &"present_id:1.0.0".to_string(),
            &"Test".to_string(),
        )
        .await
        .expect("This to work due to the mockserver");

        mock_server.verify().await;

        let temp_state = state.read().await;

        let written_state_id = temp_state
            .get("present_name")
            .expect("present_name should be present in state as what is being tested")
            .as_str()
            .expect("present_name should be a string as what is being tested");
        assert_eq!(written_state_id, "present_id:1.0.0");
    }
}
