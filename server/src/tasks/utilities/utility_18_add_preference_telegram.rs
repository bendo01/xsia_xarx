use chrono::Local;
use salvo::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, IntoActiveModel, QueryFilter,
    Set,
};
use std::io::{self, Write};
use uuid::Uuid;

use crate::library::crypto;
use crate::models::preference::telegram_bots;
use crate::tasks::Task;

pub struct AddPreferenceTelegramTask;

fn prompt(label: &str, default: Option<&str>) -> io::Result<String> {
    match default {
        Some(default) => print!("{label} [{default}]: "),
        None => print!("{label}: "),
    }
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let trimmed = input.trim();
    Ok(match default {
        Some(default) if trimmed.is_empty() => default.to_string(),
        _ => trimmed.to_string(),
    })
}

fn prompt_required(
    label: &str,
    default: Option<&str>,
) -> Result<String, Box<dyn std::error::Error>> {
    let value = prompt(label, default)?;
    if value.is_empty() {
        return Err(format!("{label} cannot be empty").into());
    }
    Ok(value)
}

fn prompt_secret(label: &str) -> Result<String, Box<dyn std::error::Error>> {
    let value = rpassword::prompt_password(format!("{label}: "))?;
    if value.trim().is_empty() {
        return Err(format!("{label} cannot be empty").into());
    }
    Ok(crypto::encrypt(value.trim()).map_err(|e| e.to_string())?)
}

#[async_trait]
impl Task for AddPreferenceTelegramTask {
    fn name(&self) -> &str {
        "utility:preference-add-telegram"
    }

    fn description(&self) -> &str {
        "Prompts for Telegram bot name, username, and BotFather token, then stores the active Telegram bot settings (token encrypted)"
    }

    async fn run(
        &self,
        db: &DatabaseConnection,
        _args: &[String],
    ) -> Result<(), Box<dyn std::error::Error>> {
        println!("\n{}", "=".repeat(60));
        println!(" ADD PREFERENCE TELEGRAM BOT");
        println!("{}", "=".repeat(60));

        let default_name = std::env::var("TELEGRAM_BOT_NAME").ok();
        let name = prompt_required(
            "Telegram bot name (e.g. tritunas_bot)",
            default_name.as_deref(),
        )?;

        let default_username = std::env::var("TELEGRAM_BOT_USERNAME").ok();
        let raw_username = prompt_required(
            "Telegram bot username (without @, e.g. my_bot)",
            default_username.as_deref(),
        )?;
        let username = raw_username.trim_start_matches('@').to_string();

        let encrypted_token = prompt_secret("Telegram BotFather HTTP API token")?;

        let now = Local::now().naive_local();

        let existing = telegram_bots::Entity::find()
            .filter(telegram_bots::Column::IsActive.eq(true))
            .filter(telegram_bots::Column::DeletedAt.is_null())
            .one(db)
            .await?;

        let action = if let Some(existing) = existing {
            let mut active = existing.into_active_model();
            active.name = Set(name.clone());
            active.username = Set(username.clone());
            active.bot_token = Set(encrypted_token);
            active.updated_at = Set(Some(now));
            active.update(db).await?;
            "updated"
        } else {
            telegram_bots::ActiveModel {
                id: Set(Uuid::new_v4()),
                name: Set(name.clone()),
                username: Set(username.clone()),
                bot_token: Set(encrypted_token),
                is_active: Set(true),
                created_at: Set(Some(now)),
                updated_at: Set(Some(now)),
                deleted_at: Set(None),
                sync_at: Set(None),
                created_by: Set(None),
                updated_by: Set(None),
            }
            .insert(db)
            .await?;
            "created"
        };

        println!("{}", "-".repeat(60));
        println!("✅ Telegram bot settings {action} for '{name}' (@{username})");
        println!("{}", "=".repeat(60));
        println!();

        Ok(())
    }
}
