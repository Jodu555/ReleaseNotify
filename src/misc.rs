use std::{error::Error, sync::Arc};

use tokio::sync::RwLock;

use crate::{Config, send_notification};

pub async fn prepare_handle_release(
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
    previous_id: &String,
    current_id: &String,
    message: &String,
) -> Result<(), Box<dyn Error + Send + Sync>> {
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
    use std::{dbg, println};

    use super::*;
    use serde_json::json;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path},
    };

    #[tokio::test]
    async fn prepare_handles_empty_release() {
        let state = Arc::new(RwLock::new(json!(
            {"present_name": "present_id:1.0.0"}
        )));
        let result = prepare_handle_release(&state, &"not_present_name".to_string()).await;
        assert_eq!(result, "");
    }

    #[tokio::test]
    async fn prepare_handles_present_release() {
        let state = Arc::new(RwLock::new(json!(
            {"present_name": "present_id:1.0.0"}
        )));
        let result = prepare_handle_release(&state, &"present_name".to_string()).await;
        assert_eq!(result, "present_id:1.0.0");
    }

    #[tokio::test]
    async fn debrief_handles_new_release() {
        let mock_server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/message"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&mock_server)
            .await;

        let config = Arc::new({
            let mut inner_config = Config::default();
            inner_config.gotify_url = mock_server.uri();
            inner_config
        });

        let state = Arc::new(RwLock::new(json!(
            {"present_name": "present_id:1.0.0"}
        )));

        dbg!(&state);
        dbg!(&config);

        println!("{:?}", mock_server.uri());

        debrief_handle_release(
            &state,
            &config,
            &"present_name".to_string(),
            &"present_id:1.0.0".to_string(),
            &"present_id:1.0.0".to_string(),
            &"Test".to_string(),
        )
        .await
        .expect("This to work due to the mockserver");

        mock_server.verify().await;
    }
}
