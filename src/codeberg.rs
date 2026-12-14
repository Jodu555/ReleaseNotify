use std::{error::Error, sync::Arc};

use tokio::sync::RwLock;

use crate::{Config, generic_git_hoster};

pub async fn handle_release_codeberg(
    config: Arc<Config>,
    state: Arc<RwLock<serde_json::Value>>,
    release_name: String,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    return generic_git_hoster::handle_release_generic_git_hoster(
        config,
        state,
        release_name,
        "codeberg.org".to_string(),
    )
    .await;
}
