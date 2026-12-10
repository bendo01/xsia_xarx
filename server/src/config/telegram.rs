use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter};
use std::env;

use super::{ConfigResult, reveal};
use crate::models::preference::telegram_bots;

#[derive(Debug, Clone, Default)]
pub struct TelegramConfig {
    pub name: String,
    pub username: String,
    /// Telegram Bot API token (decrypted in memory). Empty disables the bot.
    pub bot_token: String,
}

impl TelegramConfig {
    pub fn from_env() -> Self {
        dotenv::dotenv().ok();

        let bot_token = env::var("TELOXIDE_TOKEN")
            .or_else(|_| env::var("TELEGRAM_BOT_TOKEN"))
            .unwrap_or_default();

        Self {
            name: env::var("TELEGRAM_BOT_NAME").unwrap_or_default(),
            username: env::var("TELEGRAM_BOT_USERNAME")
                .map(|u| u.trim_start_matches('@').to_string())
                .unwrap_or_default(),
            bot_token,
        }
    }

    pub fn is_configured(&self) -> bool {
        !self.bot_token.trim().is_empty()
    }

    /// Loads the active `preference.telegram_bots` record, decrypting the bot token.
    /// Returns `Ok(None)` if no active record exists.
    pub async fn from_db<C: ConnectionTrait>(db: &C) -> ConfigResult<Option<Self>> {
        let Some(record) = telegram_bots::Entity::find()
            .filter(telegram_bots::Column::IsActive.eq(true))
            .filter(telegram_bots::Column::DeletedAt.is_null())
            .one(db)
            .await?
        else {
            return Ok(None);
        };

        let bot_token = reveal(&record.bot_token, "Telegram bot token")?;
        if bot_token.trim().is_empty() {
            return Ok(None);
        }

        Ok(Some(Self {
            name: record.name,
            username: record.username.trim_start_matches('@').to_string(),
            bot_token,
        }))
    }

    /// Loads settings from the database, falling back to `TELOXIDE_TOKEN` / `TELEGRAM_BOT_*`
    /// environment variables.
    pub async fn load<C: ConnectionTrait>(db: &C) -> ConfigResult<Self> {
        match Self::from_db(db).await? {
            Some(config) => Ok(config),
            None => Ok(Self::from_env()),
        }
    }

    /// Like [`load`](Self::load), but logs a database or decryption error and falls back
    /// to the environment so startup is not blocked if the table is not migrated yet.
    pub async fn load_or_env<C: ConnectionTrait>(db: &C) -> Self {
        Self::load(db).await.unwrap_or_else(|e| {
            tracing::error!("Failed to load Telegram bot settings from the database: {e}");
            Self::from_env()
        })
    }
}
