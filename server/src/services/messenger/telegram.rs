use chrono::{Duration, NaiveDateTime, Utc};
use sea_orm::sea_query::{Expr, ExprTrait, Func};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait,
    IntoActiveModel, QueryFilter, Set,
};
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::sync::Arc;
use teloxide::prelude::*;
use teloxide::types::{
    ButtonRequest, KeyboardButton, KeyboardMarkup, KeyboardRemove, ParseMode, ReplyMarkup,
};
use teloxide::utils::command::BotCommands;
use teloxide::utils::html;
use tokio::sync::Mutex;
use uuid::Uuid;
use validator::Validate;

use crate::config::email::EmailConfig;
use crate::config::telegram::TelegramConfig;
use crate::models::auth::user as user_entity;
use crate::models::contact::master::{owner_types, phones as phone_entity};

/// Minimum wait time between password reset token requests for the same account.
pub const RESET_COOLDOWN_SECONDS: i64 = 60;

/// Abandoned interactive recovery chats expire after 15 minutes.
const SESSION_TTL_SECONDS: i64 = 15 * 60;

const SHARE_CONTACT_BUTTON_LABEL: &str = "📱 Bagikan Nomor Telepon";
const CANCEL_BUTTON_LABEL: &str = "❌ Batal";

type HandlerResult = Result<(), Box<dyn Error + Send + Sync>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecoveryState {
    AwaitingEmail,
    AwaitingContact { email: String },
}

#[derive(Clone, Debug)]
struct ChatSession {
    state: RecoveryState,
    updated_at: NaiveDateTime,
}

struct BotContext {
    db: DatabaseConnection,
    bot_username: String,
    sessions: Mutex<HashMap<ChatId, ChatSession>>,
}

impl BotContext {
    fn new(db: DatabaseConnection, bot_username: String) -> Self {
        Self {
            db,
            bot_username,
            sessions: Mutex::new(HashMap::new()),
        }
    }

    async fn get_state(&self, chat_id: ChatId) -> Option<RecoveryState> {
        let now = Utc::now().naive_utc();
        let ttl = Duration::seconds(SESSION_TTL_SECONDS);
        let mut sessions = self.sessions.lock().await;
        sessions.retain(|_, session| now - session.updated_at < ttl);
        sessions.get(&chat_id).map(|s| s.state.clone())
    }

    async fn set_state(&self, chat_id: ChatId, state: RecoveryState) {
        let now = Utc::now().naive_utc();
        let mut sessions = self.sessions.lock().await;
        sessions.insert(
            chat_id,
            ChatSession {
                state,
                updated_at: now,
            },
        );
    }

    async fn clear_state(&self, chat_id: ChatId) {
        let mut sessions = self.sessions.lock().await;
        sessions.remove(&chat_id);
    }
}

#[allow(unreachable_code)]
mod bot_commands {
    use teloxide::utils::command::BotCommands;

    /// Supported commands for the Telegram password recovery bot.
    #[derive(BotCommands, Clone, Debug)]
    #[command(
        rename_rule = "lowercase",
        description = "Perintah yang tersedia untuk pemulihan kata sandi:"
    )]
    pub enum Command {
        /// Mulai bot dan lihat panduan penggunaan
        #[command(description = "Mulai bot dan lihat panduan penggunaan")]
        Start,
        /// Tampilkan bantuan perintah
        #[command(description = "Tampilkan daftar perintah")]
        Help,
        /// Minta token reset / pemulihan password (opsional: /reset email@domain.com)
        #[command(
            aliases = ["recovery", "recover", "forgot"],
            description = "Minta token reset password (contoh: /reset email@kampus.ac.id)"
        )]
        Reset(String),
        /// Batalkan proses reset password yang sedang berlangsung
        #[command(description = "Batalkan proses yang sedang berjalan")]
        Cancel,
    }
}

pub use bot_commands::Command;

#[derive(Validate)]
struct EmailInput<'a> {
    #[validate(email)]
    email: &'a str,
}

/// Validates and normalizes an email address entered by the user.
pub fn normalize_and_validate_email(raw: &str) -> Option<String> {
    let trimmed = raw.trim().to_lowercase();
    if trimmed.is_empty() {
        return None;
    }
    let input = EmailInput { email: &trimmed };
    if input.validate().is_ok() {
        Some(trimmed)
    } else {
        None
    }
}

/// Converts a phone number into canonical Indonesian/international digits-only format.
///
/// Examples:
/// - `0812-3456-7890` -> `Some("6281234567890")`
/// - `+62 812 3456 7890` -> `Some("6281234567890")`
/// - `6281234567890` -> `Some("6281234567890")`
/// - `006281234567890` -> `Some("6281234567890")`
pub fn canonical_phone(raw: &str) -> Option<String> {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 7 {
        return None;
    }

    let normalized = if let Some(rest) = digits.strip_prefix("00") {
        rest.to_string()
    } else if let Some(rest) = digits.strip_prefix('0') {
        format!("62{rest}")
    } else {
        digits
    };

    Some(normalized)
}

/// Returns `true` when two phone numbers refer to the same canonical number.
pub fn phones_match(lhs: &str, rhs: &str) -> bool {
    match (canonical_phone(lhs), canonical_phone(rhs)) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordResetOutcome {
    pub user_id: Uuid,
    pub user_name: String,
    pub email: String,
    pub reset_token: String,
}

#[derive(Debug)]
pub enum TelegramRecoveryError {
    /// Either the email does not exist or the verified phone number does not match the account.
    VerificationFailed,
    /// A reset token was issued too recently; the caller should wait before requesting another.
    Cooldown { retry_after_secs: i64 },
    /// Underlying database error.
    Database(sea_orm::DbErr),
}

impl fmt::Display for TelegramRecoveryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VerificationFailed => {
                write!(f, "Email or Telegram phone number did not match an account")
            }
            Self::Cooldown { retry_after_secs } => {
                write!(
                    f,
                    "Reset token requested too recently; retry in {retry_after_secs}s"
                )
            }
            Self::Database(e) => write!(f, "Database error: {e}"),
        }
    }
}

impl Error for TelegramRecoveryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Database(e) => Some(e),
            _ => None,
        }
    }
}

impl From<sea_orm::DbErr> for TelegramRecoveryError {
    fn from(err: sea_orm::DbErr) -> Self {
        Self::Database(err)
    }
}

/// Verifies that `email` belongs to an active user whose `contact_master.phones` records
/// match the Telegram-verified `telegram_phone`, then generates and stores a 1-hour
/// `reset_token` on `auth.users` compatible with `POST /api/v1/auth/reset-password`.
pub async fn request_password_reset_by_telegram<C: ConnectionTrait>(
    db: &C,
    email: &str,
    telegram_phone: &str,
    now: NaiveDateTime,
) -> Result<PasswordResetOutcome, TelegramRecoveryError> {
    let normalized_email =
        normalize_and_validate_email(email).ok_or(TelegramRecoveryError::VerificationFailed)?;

    if canonical_phone(telegram_phone).is_none() {
        return Err(TelegramRecoveryError::VerificationFailed);
    }

    let Some(existing) = user_entity::Entity::find()
        .filter(
            Expr::expr(Func::lower(Expr::col(user_entity::Column::Email)))
                .eq(normalized_email.as_str()),
        )
        .filter(user_entity::Column::DeletedAt.is_null())
        .one(db)
        .await?
    else {
        return Err(TelegramRecoveryError::VerificationFailed);
    };

    let registered_phones = phone_entity::Entity::find()
        .filter(phone_entity::Column::PhoneableType.eq(owner_types::INDIVIDUAL))
        .filter(phone_entity::Column::PhoneableId.eq(existing.individual_id))
        .filter(phone_entity::Column::DeletedAt.is_null())
        .all(db)
        .await?;

    let phone_verified = registered_phones
        .iter()
        .any(|p| phones_match(&p.phone_number, telegram_phone));

    if !phone_verified {
        return Err(TelegramRecoveryError::VerificationFailed);
    }

    if let Some(sent_at) = existing.reset_sent_at {
        let elapsed = now - sent_at;
        let cooldown = Duration::seconds(RESET_COOLDOWN_SECONDS);
        if elapsed >= Duration::zero() && elapsed < cooldown {
            let secs = (cooldown - elapsed).num_seconds();
            let remaining = if secs > 1 { secs } else { 1 };
            return Err(TelegramRecoveryError::Cooldown {
                retry_after_secs: remaining,
            });
        }
    }

    let reset_token = Uuid::new_v4().to_string();
    let user_id = existing.id;
    let user_name = existing.name.clone();
    let user_email = existing.email.clone();

    let mut active_model = existing.into_active_model();
    active_model.reset_token = Set(Some(reset_token.clone()));
    active_model.reset_sent_at = Set(Some(now));
    active_model.updated_at = Set(now);
    active_model.update(db).await?;

    Ok(PasswordResetOutcome {
        user_id,
        user_name,
        email: user_email,
        reset_token,
    })
}

/// Builds the frontend password reset URL using the same path and query parameters as
/// `mailers::auth::reset_password`.
pub fn build_reset_url(app_url: &str, token: &str, email: &str) -> String {
    let base = app_url.trim_end_matches('/');
    format!(
        "{base}/authentification/password-reset?token={}&email={}",
        urlencoding::encode(token),
        urlencoding::encode(email)
    )
}

/// Formats the Telegram HTML message containing the reset token and direct reset link.
pub fn format_reset_message(
    outcome: &PasswordResetOutcome,
    app_url: &str,
    system_name: &str,
) -> String {
    let reset_url = build_reset_url(app_url, &outcome.reset_token, &outcome.email);
    let escaped_name = html::escape(&outcome.user_name);
    let escaped_system = html::escape(system_name);
    let escaped_email = html::escape(&outcome.email);
    let escaped_token = html::escape(&outcome.reset_token);
    let escaped_url = html::escape(&reset_url);

    format!(
        "🔐 <b>Token Reset Password — {escaped_system}</b>\n\n\
        Halo <b>{escaped_name}</b>,\n\
        Permintaan pemulihan kata sandi untuk akun <code>{escaped_email}</code> berhasil diverifikasi.\n\n\
        <b>Token Reset Anda</b> (ketuk untuk menyalin):\n\
        <code>{escaped_token}</code>\n\n\
        <b>Tautan Reset Password:</b>\n\
        <a href=\"{escaped_url}\">Buka Halaman Reset Password</a>\n\n\
        ⏱ Token ini hanya berlaku selama <b>1 jam</b>.\n\
        ⚠️ Jangan bagikan token ini kepada siapa pun."
    )
}

fn contact_request_keyboard() -> ReplyMarkup {
    let share_contact =
        KeyboardButton::new(SHARE_CONTACT_BUTTON_LABEL).request(ButtonRequest::Contact);
    let cancel = KeyboardButton::new(CANCEL_BUTTON_LABEL);
    ReplyMarkup::Keyboard(
        KeyboardMarkup::new(vec![vec![share_contact], vec![cancel]])
            .resize_keyboard()
            .one_time_keyboard(),
    )
}

fn remove_keyboard() -> ReplyMarkup {
    ReplyMarkup::KeyboardRemove(KeyboardRemove::new())
}

async fn prompt_for_contact(
    bot: &Bot,
    ctx: &BotContext,
    chat_id: ChatId,
    email: String,
) -> HandlerResult {
    ctx.set_state(
        chat_id,
        RecoveryState::AwaitingContact {
            email: email.clone(),
        },
    )
    .await;

    let escaped_email = html::escape(&email);
    bot.send_message(
        chat_id,
        format!(
            "Email <code>{escaped_email}</code> diterima.\n\n\
            Langkah berikutnya: silakan tekan tombol <b>\"{SHARE_CONTACT_BUTTON_LABEL}\"</b> di bawah \
            untuk memverifikasi nomor telepon yang terdaftar pada akun Anda.\n\n\
            Ketik /cancel untuk membatalkan."
        ),
    )
    .parse_mode(ParseMode::Html)
    .reply_markup(contact_request_keyboard())
    .await?;

    Ok(())
}

async fn handle_start(bot: &Bot, ctx: &BotContext, chat_id: ChatId) -> HandlerResult {
    ctx.clear_state(chat_id).await;
    let system_name = EmailConfig::from_env().system_name;
    let escaped_system = html::escape(&system_name);

    bot.send_message(
        chat_id,
        format!(
            "👋 Selamat datang di Bot Pemulihan Password <b>{escaped_system}</b>.\n\n\
            Anda dapat meminta token reset password akun Anda melalui bot ini dengan langkah berikut:\n\
            1. Kirim perintah /reset (atau <code>/reset email@anda.ac.id</code>)\n\
            2. Masukkan email akun yang terdaftar\n\
            3. Tekan tombol <b>{SHARE_CONTACT_BUTTON_LABEL}</b> untuk verifikasi kepemilikan nomor telepon\n\n\
            Gunakan /help untuk melihat semua perintah."
        ),
    )
    .parse_mode(ParseMode::Html)
    .reply_markup(remove_keyboard())
    .await?;
    Ok(())
}

async fn handle_cancel(bot: &Bot, ctx: &BotContext, chat_id: ChatId) -> HandlerResult {
    ctx.clear_state(chat_id).await;
    bot.send_message(
        chat_id,
        "Proses reset password dibatalkan. Kirim /reset kapan saja jika Anda ingin memulai lagi.",
    )
    .reply_markup(remove_keyboard())
    .await?;
    Ok(())
}

async fn handle_reset_command(
    bot: &Bot,
    ctx: &BotContext,
    chat_id: ChatId,
    email_arg: &str,
) -> HandlerResult {
    let trimmed = email_arg.trim();
    if trimmed.is_empty() {
        ctx.set_state(chat_id, RecoveryState::AwaitingEmail).await;
        bot.send_message(
            chat_id,
            "Silakan masukkan alamat <b>email</b> akun Anda yang terdaftar.\n\nKetik /cancel untuk membatalkan.",
        )
        .parse_mode(ParseMode::Html)
        .reply_markup(remove_keyboard())
        .await?;
        return Ok(());
    }

    match normalize_and_validate_email(trimmed) {
        Some(email) => prompt_for_contact(bot, ctx, chat_id, email).await,
        None => {
            ctx.set_state(chat_id, RecoveryState::AwaitingEmail).await;
            bot.send_message(
                chat_id,
                "⚠️ Format email tidak valid. Silakan ketik ulang alamat email akun Anda yang benar (contoh: <code>nama@kampus.ac.id</code>).",
            )
            .parse_mode(ParseMode::Html)
            .reply_markup(remove_keyboard())
            .await?;
            Ok(())
        }
    }
}

async fn handle_receive_email(bot: &Bot, ctx: &BotContext, msg: &Message) -> HandlerResult {
    let Some(text) = msg.text() else {
        bot.send_message(
            msg.chat.id,
            "Silakan kirim alamat email Anda dalam bentuk teks biasa, atau ketik /cancel untuk membatalkan.",
        )
        .await?;
        return Ok(());
    };

    if text.trim() == CANCEL_BUTTON_LABEL {
        return handle_cancel(bot, ctx, msg.chat.id).await;
    }

    match normalize_and_validate_email(text) {
        Some(email) => prompt_for_contact(bot, ctx, msg.chat.id, email).await,
        None => {
            bot.send_message(
                msg.chat.id,
                "⚠️ Format email tidak valid. Silakan kirim alamat email yang benar, atau ketik /cancel untuk membatalkan.",
            )
            .await?;
            Ok(())
        }
    }
}

async fn handle_receive_contact(
    bot: &Bot,
    ctx: &BotContext,
    email: &str,
    msg: &Message,
) -> HandlerResult {
    if msg.text().is_some_and(|t| t.trim() == CANCEL_BUTTON_LABEL) {
        return handle_cancel(bot, ctx, msg.chat.id).await;
    }

    let Some(contact) = msg.contact() else {
        bot.send_message(
            msg.chat.id,
            format!(
                "⚠️ Mohon gunakan tombol <b>\"{SHARE_CONTACT_BUTTON_LABEL}\"</b> di bawah untuk verifikasi nomor telepon (bukan mengetik nomor secara manual), atau ketik /cancel untuk membatalkan."
            ),
        )
        .parse_mode(ParseMode::Html)
        .reply_markup(contact_request_keyboard())
        .await?;
        return Ok(());
    };

    let sender_id = msg.from.as_ref().map(|u| u.id);
    if sender_id.is_none() || contact.user_id != sender_id {
        tracing::warn!(
            chat_id = %msg.chat.id,
            "Rejected Telegram password reset attempt with mismatched contact user_id"
        );
        bot.send_message(
            msg.chat.id,
            "⚠️ Anda harus membagikan nomor telepon akun Telegram Anda sendiri menggunakan tombol di bawah.",
        )
        .reply_markup(contact_request_keyboard())
        .await?;
        return Ok(());
    }

    let now = Utc::now().naive_utc();
    match request_password_reset_by_telegram(&ctx.db, email, &contact.phone_number, now).await {
        Ok(outcome) => {
            let email_cfg = EmailConfig::from_env();
            let text = format_reset_message(&outcome, &email_cfg.app_url, &email_cfg.system_name);

            tracing::info!(
                user_id = %outcome.user_id,
                chat_id = %msg.chat.id,
                "Issued password reset token via Telegram"
            );

            ctx.clear_state(msg.chat.id).await;
            bot.send_message(msg.chat.id, text)
                .parse_mode(ParseMode::Html)
                .reply_markup(remove_keyboard())
                .await?;
        }
        Err(TelegramRecoveryError::Cooldown { retry_after_secs }) => {
            ctx.clear_state(msg.chat.id).await;
            bot.send_message(
                msg.chat.id,
                format!(
                    "⏳ Token reset password baru saja dibuat. Silakan tunggu {retry_after_secs} detik sebelum meminta token baru."
                ),
            )
            .reply_markup(remove_keyboard())
            .await?;
        }
        Err(TelegramRecoveryError::VerificationFailed) => {
            tracing::info!(
                chat_id = %msg.chat.id,
                "Telegram password reset verification failed"
            );
            ctx.clear_state(msg.chat.id).await;
            bot.send_message(
                msg.chat.id,
                "❌ Email atau nomor telepon tidak cocok dengan data akun Anda.\n\n\
                Pastikan Anda menggunakan email dan nomor Telegram yang terdaftar di sistem, \
                atau hubungi administrator jika nomor telepon Anda belum terdaftar.\n\n\
                Kirim /reset untuk mencoba lagi.",
            )
            .reply_markup(remove_keyboard())
            .await?;
        }
        Err(TelegramRecoveryError::Database(err)) => {
            tracing::error!("Database error during Telegram password reset: {err}");
            ctx.clear_state(msg.chat.id).await;
            bot.send_message(
                msg.chat.id,
                "⚠️ Terjadi gangguan sementara pada server. Silakan coba lagi beberapa saat lagi.",
            )
            .reply_markup(remove_keyboard())
            .await?;
        }
    }

    Ok(())
}

async fn handle_message(bot: Bot, msg: Message, ctx: Arc<BotContext>) -> HandlerResult {
    let parsed_cmd = msg
        .text()
        .and_then(|text| Command::parse(text, &ctx.bot_username).ok());

    if !msg.chat.is_private() {
        if parsed_cmd.is_some() {
            bot.send_message(
                msg.chat.id,
                "🔒 Untuk menjaga keamanan akun Anda, silakan kirim pesan pribadi (DM) langsung ke bot ini dan gunakan perintah /reset.",
            )
            .await?;
        }
        return Ok(());
    }

    if let Some(cmd) = parsed_cmd {
        return match cmd {
            Command::Start => handle_start(&bot, &ctx, msg.chat.id).await,
            Command::Help => {
                bot.send_message(msg.chat.id, Command::descriptions().to_string())
                    .await?;
                Ok(())
            }
            Command::Cancel => handle_cancel(&bot, &ctx, msg.chat.id).await,
            Command::Reset(email_arg) => {
                handle_reset_command(&bot, &ctx, msg.chat.id, &email_arg).await
            }
        };
    }

    match ctx.get_state(msg.chat.id).await {
        Some(RecoveryState::AwaitingEmail) => handle_receive_email(&bot, &ctx, &msg).await,
        Some(RecoveryState::AwaitingContact { email }) => {
            handle_receive_contact(&bot, &ctx, &email, &msg).await
        }
        None => {
            bot.send_message(
                msg.chat.id,
                "Kirim /reset untuk meminta token reset password, atau /help untuk melihat daftar perintah.",
            )
            .await?;
            Ok(())
        }
    }
}

/// Loads the Telegram bot configuration from `preference.telegram_bots` (falling back to
/// `TELOXIDE_TOKEN` / `TELEGRAM_BOT_TOKEN`) and, if configured, spawns the teloxide
/// long-polling dispatcher in a background Tokio task.
pub async fn start_telegram_bot(db: DatabaseConnection) {
    let config = TelegramConfig::load_or_env(&db).await;
    if !config.is_configured() {
        println!(
            "Telegram bot not configured (set preference.telegram_bots or TELOXIDE_TOKEN); skipping bot startup"
        );
        return;
    }

    let configured_username = config.username.clone();
    let label = if !config.username.is_empty() {
        format!("@{}", config.username)
    } else if !config.name.is_empty() {
        config.name.clone()
    } else {
        "telegram bot".to_string()
    };

    let bot = Bot::new(config.bot_token);
    let task_label = label.clone();

    tokio::spawn(async move {
        let bot_username = match bot.get_me().await {
            Ok(me) => me.username().to_string(),
            Err(err) => {
                tracing::warn!("Failed to fetch Telegram bot identity via getMe: {err}");
                configured_username
            }
        };

        if let Err(err) = bot.set_my_commands(Command::bot_commands()).await {
            tracing::warn!("Failed to register Telegram bot commands: {err}");
        }

        let ctx = Arc::new(BotContext::new(db, bot_username));
        let handler = Update::filter_message().endpoint(handle_message);

        tracing::info!("Starting Telegram password recovery bot ({task_label}) via long polling");

        Dispatcher::builder(bot, handler)
            .dependencies(dptree::deps![ctx])
            .default_handler(|upd| async move {
                tracing::debug!("Unhandled Telegram update: {:?}", upd.id);
            })
            .build()
            .dispatch()
            .await;

        tracing::warn!("Telegram password recovery bot dispatcher stopped ({task_label})");
    });

    println!("Telegram password recovery bot started ({label})");
}
