use std::{error::Error, sync::Arc};

use better_feed::model::Entry;
use tokio::sync::RwLock;

use crate::{Config, misc};

pub async fn get_latest_rss_item(url: String) -> Result<Entry, String> {
    let content = reqwest::get(url)
        .await
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    let parsed_feed = better_feed::parser::parse(&content[..]).map_err(|e| e.to_string())?;

    parsed_feed
        .entries
        .into_iter()
        .next()
        .ok_or_else(|| "Feed has no entries".to_string())
}

pub async fn handle_release_generic_git_hoster(
    config: Arc<Config>,
    state: Arc<RwLock<serde_json::Value>>,
    release_name: String,
    hostname: String,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let gitlab_suffix = if hostname.contains("gitlab") {
        "-/"
    } else {
        ""
    };
    let latest_item = get_latest_rss_item(format!(
        "https://{}/{}/{}releases.atom",
        hostname, release_name, gitlab_suffix
    ))
    .await?;
    let current_id = &latest_item.id;

    let link = &latest_item.links.get(0);

    let title = &latest_item.title;
    let title_text = match title {
        Some(title) => format!("{}\n", title.content),
        None => "".to_string(),
    };

    let message = match link {
        Some(link) => format!("{}{}", title_text, link.href),
        None => format!("{}https://{}/{}", title_text, hostname, &release_name),
    };

    misc::debrief_handle_release(&state, &config, &release_name, &current_id, &message).await?;
    Ok(())
}

#[cfg(test)]
mod test {
    use std::assert_eq;

    use crate::generic_git_hoster::get_latest_rss_item;

    #[tokio::test]
    async fn github_get_latest_rss_item_returns() {
        let result = get_latest_rss_item("https://github.com/atom/atom/releases.atom".to_string())
            .await
            .unwrap();
        assert_eq!(result.id, "tag:github.com,2008:Repository/3228505/v1.63.1");
    }

    #[tokio::test]
    async fn codeberg_get_latest_rss_item_returns() {
        let result = get_latest_rss_item(
            "https://codeberg.org/librewolf-archive/bsys6/releases.atom".to_string(),
        )
        .await
        .unwrap();
        assert_eq!(
            result.id,
            "1556993: https://codeberg.org/librewolf-archive/bsys6/releases/tag/116.0.2-1"
        );
    }

    #[tokio::test]
    async fn gitlab_get_latest_rss_item_returns() {
        let result = get_latest_rss_item(
            "https://gitlab.com/gitlab-org/gitlab-svgs/-/releases.atom".to_string(),
        )
        .await
        .unwrap();
        assert_eq!(
            result.id,
            "https://gitlab.com/gitlab-org/gitlab-svgs/-/releases/v3.149.0"
        );
    }
}
