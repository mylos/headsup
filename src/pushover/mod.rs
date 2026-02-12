use crate::config::{self, PushoverConfig};
use crate::email::EmailContent;
use crate::error::{HeadsupError, Result};
use std::collections::HashMap;

const PUSHOVER_API_URL: &str = "https://api.pushover.net/1/messages.json";

/// Send a notification via Pushover (blocking wrapper)
pub fn send_pushover(config: &PushoverConfig, content: &EmailContent) -> Result<()> {
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(send_pushover_async(config, content))
    })
}

/// Send a notification via Pushover
async fn send_pushover_async(config: &PushoverConfig, content: &EmailContent) -> Result<()> {
    let token = config::get_pushover_token(&config.api_token_command)?;

    let client = reqwest::Client::new();

    let mut params: HashMap<&str, String> = HashMap::new();
    params.insert("token", token);
    params.insert("user", config.user_key.clone());
    params.insert("title", content.subject.clone());
    params.insert("message", content.body.clone());
    params.insert("priority", config.priority.to_string());

    if let Some(ref device) = config.device {
        params.insert("device", device.clone());
    }

    let response = client
        .post(PUSHOVER_API_URL)
        .form(&params)
        .send()
        .await
        .map_err(|e| HeadsupError::Email(format!("Failed to send Pushover notification: {}", e)))?;

    if response.status().is_success() {
        Ok(())
    } else {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        Err(HeadsupError::Email(format!(
            "Pushover API error ({}): {}",
            status, body
        )))
    }
}

/// Send a test notification via Pushover
pub fn send_test_pushover(config: &PushoverConfig) -> Result<()> {
    let content = EmailContent {
        subject: "[Headsup] Test Notification".to_string(),
        body: "This is a test notification to verify your Pushover configuration is working correctly.\n\nIf you're reading this, your Pushover settings are configured properly!".to_string(),
    };
    send_pushover(config, &content)
}

/// Validate Pushover configuration (without sending)
pub fn validate_pushover_config(config: &PushoverConfig) -> Result<()> {
    if config.user_key.is_empty() {
        return Err(HeadsupError::ConfigInvalid(
            "Pushover user_key is required".to_string(),
        ));
    }
    if config.api_token_command.is_empty() {
        return Err(HeadsupError::ConfigInvalid(
            "Pushover api_token_command is required".to_string(),
        ));
    }
    if config.priority < -2 || config.priority > 2 {
        return Err(HeadsupError::ConfigInvalid(
            "Pushover priority must be between -2 and 2".to_string(),
        ));
    }
    Ok(())
}
