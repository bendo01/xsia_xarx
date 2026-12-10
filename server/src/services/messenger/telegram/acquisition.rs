use argon2::{
    Argon2,
    password_hash::{PasswordHasher, SaltString, rand_core::OsRng},
};
use chrono::NaiveDateTime;
use sea_orm::sea_query::{Expr, ExprTrait, Func};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QueryOrder, Set,
};
use std::error::Error;
use std::fmt;
use teloxide::utils::html;
use uuid::Uuid;

use crate::controllers::auth::user::generate_random_token;
use crate::models::academic::student::master::students as student_entity;
use crate::models::auth::{role as role_entity, user as user_entity};
use crate::models::contact::master::{owner_types, phones as phone_entity};
use crate::models::institution::master::units as unit_entity;
use crate::models::institution::reference::position_type as position_type_entity;
use crate::models::person::master::individual as individual_entity;

use super::{
    PasswordResetOutcome, TelegramRecoveryError, build_reset_url, canonical_phone,
    find_user_by_telegram_id, issue_reset_token, normalize_and_validate_email, phones_match,
};

pub const STUDENT_ROLEABLE_TYPE: &str = "App\\Models\\Academic\\Student\\Master\\Student";
pub const STUDENT_POSITION_TYPE_NAME: &str = "Mahasiswa";
pub const MIN_PASSWORD_LENGTH: usize = 6;
pub const MAX_PASSWORD_LENGTH: usize = 128;

/// Trims and validates a student identifier such as NIK or NIM.
pub fn normalize_identifier(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 64 || trimmed.chars().any(|c| c.is_control())
    {
        return None;
    }
    Some(trimmed.to_string())
}

/// Validates a plaintext password entered during Telegram account acquisition.
pub fn validate_acquisition_password(raw: &str) -> Result<(), &'static str> {
    if raw.trim().is_empty() || raw.chars().any(|c| c.is_control()) {
        return Err("Kata sandi tidak boleh kosong atau mengandung karakter kontrol.");
    }
    let len = raw.chars().count();
    if len < MIN_PASSWORD_LENGTH {
        return Err("Kata sandi minimal 6 karakter.");
    }
    if len > MAX_PASSWORD_LENGTH {
        return Err("Kata sandi maksimal 128 karakter.");
    }
    Ok(())
}

fn hash_password_argon2(password: &str) -> Result<String, TelegramAcquisitionError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| TelegramAcquisitionError::PasswordHash(e.to_string()))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedStudent {
    pub individual_id: Uuid,
    pub individual_name: String,
    pub student_id: Uuid,
    pub student_code: String,
    pub canonical_phone: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StudentAcquisitionCheck {
    /// Identity verified and this individual does not yet have an `auth.users` account.
    ReadyToCreate(VerifiedStudent),
    /// This individual already has an `auth.users` account AND their Telegram phone matches
    /// a registered phone in `contact_master.phones`, so Telegram was linked (if not already)
    /// and a 1-hour password reset token was issued.
    ExistingAccountReset(PasswordResetOutcome),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountAcquisitionOutcome {
    pub user_id: Uuid,
    pub role_id: Uuid,
    pub individual_id: Uuid,
    pub student_id: Uuid,
    pub user_name: String,
    pub student_code: String,
    pub email: String,
    pub phone_number: String,
    pub phone_saved: bool,
}

#[derive(Debug)]
pub enum TelegramAcquisitionError {
    /// NIK, NIM, student-individual link, unit, or institution did not match.
    VerificationFailed,
    /// This Telegram user is already linked to another active user account.
    TelegramAlreadyLinked,
    /// The individual already has an account, and either their Telegram phone does not match
    /// any registered phone or the account is already linked to a different Telegram account.
    AccountAlreadyExistsNotVerified,
    /// Email format is invalid.
    InvalidEmail,
    /// Email is already used by another active user account.
    EmailAlreadyInUse,
    /// Password failed validation.
    InvalidPassword(&'static str),
    /// Password reset cooldown applies when redirecting an existing account to password reset.
    Cooldown { retry_after_secs: i64 },
    /// The required "Mahasiswa" position type was not found in `institution_reference.position_types`.
    PositionTypeNotFound,
    /// Argon2 password hashing error.
    PasswordHash(String),
    /// Underlying database error.
    Database(sea_orm::DbErr),
}

impl fmt::Display for TelegramAcquisitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VerificationFailed => write!(f, "Student identity verification failed"),
            Self::TelegramAlreadyLinked => {
                write!(f, "Telegram account is already linked to an active user")
            }
            Self::AccountAlreadyExistsNotVerified => {
                write!(
                    f,
                    "Individual already has an account and Telegram verification did not match"
                )
            }
            Self::InvalidEmail => write!(f, "Invalid email address"),
            Self::EmailAlreadyInUse => write!(f, "Email address is already in use"),
            Self::InvalidPassword(msg) => write!(f, "Invalid password: {msg}"),
            Self::Cooldown { retry_after_secs } => {
                write!(
                    f,
                    "Reset token requested too recently; retry in {retry_after_secs}s"
                )
            }
            Self::PositionTypeNotFound => {
                write!(f, "Position type '{STUDENT_POSITION_TYPE_NAME}' not found")
            }
            Self::PasswordHash(msg) => write!(f, "Password hashing failed: {msg}"),
            Self::Database(e) => write!(f, "Database error: {e}"),
        }
    }
}

impl Error for TelegramAcquisitionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Database(e) => Some(e),
            _ => None,
        }
    }
}

impl From<sea_orm::DbErr> for TelegramAcquisitionError {
    fn from(err: sea_orm::DbErr) -> Self {
        Self::Database(err)
    }
}

impl From<TelegramRecoveryError> for TelegramAcquisitionError {
    fn from(err: TelegramRecoveryError) -> Self {
        match err {
            TelegramRecoveryError::VerificationFailed => Self::AccountAlreadyExistsNotVerified,
            TelegramRecoveryError::Cooldown { retry_after_secs } => {
                Self::Cooldown { retry_after_secs }
            }
            TelegramRecoveryError::Database(e) => Self::Database(e),
        }
    }
}

/// Returns `true` if no active (non-deleted) user uses `normalized_email` (case-insensitive).
pub async fn is_email_available<C: ConnectionTrait>(
    db: &C,
    normalized_email: &str,
) -> Result<bool, sea_orm::DbErr> {
    let existing = user_entity::Entity::find()
        .filter(Expr::expr(Func::lower(Expr::col(user_entity::Column::Email))).eq(normalized_email))
        .filter(user_entity::Column::DeletedAt.is_null())
        .one(db)
        .await?;

    Ok(existing.is_none())
}

async fn find_verified_student_records<C: ConnectionTrait>(
    db: &C,
    nik: &str,
    student_code: &str,
    institution_id: Option<Uuid>,
) -> Result<(individual_entity::Model, student_entity::Model), TelegramAcquisitionError> {
    let Some(individual) = individual_entity::Entity::find()
        .filter(individual_entity::Column::Code.eq(nik))
        .filter(individual_entity::Column::DeletedAt.is_null())
        .one(db)
        .await?
    else {
        return Err(TelegramAcquisitionError::VerificationFailed);
    };

    let lower_student_code = student_code.to_lowercase();
    let Some(student) = student_entity::Entity::find()
        .filter(
            Expr::expr(Func::lower(Expr::col(student_entity::Column::Code)))
                .eq(lower_student_code.as_str()),
        )
        .filter(student_entity::Column::DeletedAt.is_null())
        .one(db)
        .await?
    else {
        return Err(TelegramAcquisitionError::VerificationFailed);
    };

    if student.individual_id != individual.id {
        return Err(TelegramAcquisitionError::VerificationFailed);
    }

    let Some(unit) = unit_entity::Entity::find_by_id(student.unit_id)
        .filter(unit_entity::Column::DeletedAt.is_null())
        .one(db)
        .await?
    else {
        return Err(TelegramAcquisitionError::VerificationFailed);
    };

    if institution_id.is_some_and(|expected| unit.institution_id != expected) {
        return Err(TelegramAcquisitionError::VerificationFailed);
    }

    Ok((individual, student))
}

async fn find_existing_user_by_individual<C: ConnectionTrait>(
    db: &C,
    individual_id: Uuid,
) -> Result<Option<user_entity::Model>, sea_orm::DbErr> {
    user_entity::Entity::find()
        .filter(user_entity::Column::IndividualId.eq(individual_id))
        .filter(user_entity::Column::DeletedAt.is_null())
        .order_by_asc(user_entity::Column::CreatedAt)
        .one(db)
        .await
}

/// Verifies student identity (NIK + NIM + institution) and checks whether the individual
/// already has an account.
///
/// - If the individual does not have an account yet, returns [`StudentAcquisitionCheck::ReadyToCreate`].
/// - If the individual already has an account and `telegram_phone` matches a registered phone in
///   `contact_master.phones`, links `telegram_id` (if not already bound) and issues a 1-hour
///   password reset token, returning [`StudentAcquisitionCheck::ExistingAccountReset`].
/// - Otherwise returns an error without creating any duplicate account.
pub async fn verify_student_for_telegram_acquisition<C: ConnectionTrait>(
    db: &C,
    nik: &str,
    student_code: &str,
    telegram_phone: &str,
    telegram_id: i64,
    institution_id: Option<Uuid>,
    now: NaiveDateTime,
) -> Result<StudentAcquisitionCheck, TelegramAcquisitionError> {
    if telegram_id <= 0 {
        return Err(TelegramAcquisitionError::VerificationFailed);
    }

    let nik = normalize_identifier(nik).ok_or(TelegramAcquisitionError::VerificationFailed)?;
    let student_code =
        normalize_identifier(student_code).ok_or(TelegramAcquisitionError::VerificationFailed)?;
    let canonical_phone =
        canonical_phone(telegram_phone).ok_or(TelegramAcquisitionError::VerificationFailed)?;

    if find_user_by_telegram_id(db, telegram_id).await?.is_some() {
        return Err(TelegramAcquisitionError::TelegramAlreadyLinked);
    }

    let (individual, student) =
        find_verified_student_records(db, &nik, &student_code, institution_id).await?;

    if let Some(existing_user) = find_existing_user_by_individual(db, individual.id).await? {
        if existing_user
            .telegram_id
            .is_some_and(|bound_id| bound_id != telegram_id)
        {
            return Err(TelegramAcquisitionError::AccountAlreadyExistsNotVerified);
        }

        let registered_phones = phone_entity::Entity::find()
            .filter(phone_entity::Column::PhoneableType.eq(owner_types::INDIVIDUAL))
            .filter(phone_entity::Column::PhoneableId.eq(individual.id))
            .filter(phone_entity::Column::DeletedAt.is_null())
            .all(db)
            .await?;

        let phone_verified = registered_phones
            .iter()
            .any(|p| phones_match(&p.phone_number, telegram_phone));

        if !phone_verified {
            return Err(TelegramAcquisitionError::AccountAlreadyExistsNotVerified);
        }

        let link_telegram_id = if existing_user.telegram_id.is_none() {
            Some(telegram_id)
        } else {
            None
        };

        let outcome = issue_reset_token(db, existing_user, link_telegram_id, now).await?;
        return Ok(StudentAcquisitionCheck::ExistingAccountReset(outcome));
    }

    Ok(StudentAcquisitionCheck::ReadyToCreate(VerifiedStudent {
        individual_id: individual.id,
        individual_name: individual.name,
        student_id: student.id,
        student_code: student.code,
        canonical_phone,
    }))
}

/// Completes student account acquisition via Telegram:
/// re-verifies NIK + NIM + institution + uniqueness constraints, creates an active `auth.users`
/// record with `telegram_id` linked, assigns the `Mahasiswa` role in `auth.roles`, and stores
/// the canonical phone number in `contact_master.phones` if not already present.
#[allow(clippy::too_many_arguments)]
pub async fn acquire_student_account_by_telegram<C: ConnectionTrait>(
    db: &C,
    nik: &str,
    student_code: &str,
    email: &str,
    password: &str,
    telegram_phone: &str,
    telegram_id: i64,
    institution_id: Option<Uuid>,
    now: NaiveDateTime,
) -> Result<AccountAcquisitionOutcome, TelegramAcquisitionError> {
    if telegram_id <= 0 {
        return Err(TelegramAcquisitionError::VerificationFailed);
    }

    let nik = normalize_identifier(nik).ok_or(TelegramAcquisitionError::VerificationFailed)?;
    let student_code =
        normalize_identifier(student_code).ok_or(TelegramAcquisitionError::VerificationFailed)?;
    let normalized_email =
        normalize_and_validate_email(email).ok_or(TelegramAcquisitionError::InvalidEmail)?;
    validate_acquisition_password(password).map_err(TelegramAcquisitionError::InvalidPassword)?;
    let canonical_phone =
        canonical_phone(telegram_phone).ok_or(TelegramAcquisitionError::VerificationFailed)?;

    if find_user_by_telegram_id(db, telegram_id).await?.is_some() {
        return Err(TelegramAcquisitionError::TelegramAlreadyLinked);
    }

    let (individual, student) =
        find_verified_student_records(db, &nik, &student_code, institution_id).await?;

    if find_existing_user_by_individual(db, individual.id)
        .await?
        .is_some()
    {
        return Err(TelegramAcquisitionError::AccountAlreadyExistsNotVerified);
    }

    if !is_email_available(db, &normalized_email).await? {
        return Err(TelegramAcquisitionError::EmailAlreadyInUse);
    }

    let position_type = position_type_entity::Entity::find()
        .filter(position_type_entity::Column::Name.eq(STUDENT_POSITION_TYPE_NAME))
        .filter(position_type_entity::Column::DeletedAt.is_null())
        .one(db)
        .await?
        .ok_or(TelegramAcquisitionError::PositionTypeNotFound)?;

    let hashed_password = hash_password_argon2(password)?;
    let user_id = Uuid::new_v4();
    let pid = Uuid::new_v4();
    let role_id = Uuid::new_v4();
    let api_key = generate_random_token(32);

    let user_active = user_entity::ActiveModel {
        id: Set(user_id),
        pid: Set(pid),
        email: Set(normalized_email.clone()),
        password: Set(hashed_password),
        api_key: Set(api_key),
        name: Set(individual.name.clone()),
        individual_id: Set(individual.id),
        is_active: Set(true),
        current_role_id: Set(Some(role_id)),
        reset_token: Set(None),
        reset_sent_at: Set(None),
        email_verification_token: Set(None),
        email_verification_sent_at: Set(None),
        email_verified_at: Set(Some(now)),
        magic_link_token: Set(None),
        magic_link_expiration: Set(None),
        telegram_id: Set(Some(telegram_id)),
        telegram_linked_at: Set(Some(now)),
        created_at: Set(now),
        updated_at: Set(now),
        deleted_at: Set(None),
        created_by: Set(None),
        updated_by: Set(None),
    };
    user_active.insert(db).await?;

    let role_active = role_entity::ActiveModel {
        id: Set(role_id),
        name: Set(STUDENT_POSITION_TYPE_NAME.to_string()),
        user_id: Set(Some(user_id)),
        position_type_id: Set(Some(position_type.id)),
        roleable_id: Set(Some(student.id)),
        roleable_type: Set(Some(STUDENT_ROLEABLE_TYPE.to_string())),
        created_at: Set(now),
        updated_at: Set(now),
        deleted_at: Set(None),
        sync_at: Set(None),
        created_by: Set(None),
        updated_by: Set(None),
    };
    role_active.insert(db).await?;

    let existing_phones = phone_entity::Entity::find()
        .filter(phone_entity::Column::PhoneableType.eq(owner_types::INDIVIDUAL))
        .filter(phone_entity::Column::PhoneableId.eq(individual.id))
        .filter(phone_entity::Column::DeletedAt.is_null())
        .all(db)
        .await?;

    let phone_exists = existing_phones
        .iter()
        .any(|p| phones_match(&p.phone_number, &canonical_phone));

    let phone_saved = if !phone_exists {
        let phone_active = phone_entity::ActiveModel {
            id: Set(Uuid::new_v4()),
            phone_number: Set(canonical_phone.clone()),
            phone_type_id: Set(None),
            phoneable_id: Set(individual.id),
            phoneable_type: Set(owner_types::INDIVIDUAL.to_string()),
            created_at: Set(Some(now)),
            updated_at: Set(Some(now)),
            deleted_at: Set(None),
            sync_at: Set(None),
            created_by: Set(None),
            updated_by: Set(None),
        };
        phone_active.insert(db).await?;
        true
    } else {
        false
    };

    Ok(AccountAcquisitionOutcome {
        user_id,
        role_id,
        individual_id: individual.id,
        student_id: student.id,
        user_name: individual.name,
        student_code: student.code,
        email: normalized_email,
        phone_number: canonical_phone,
        phone_saved,
    })
}

/// Builds the frontend login URL matching `mailers::auth::account_created`.
pub fn build_login_url(app_url: &str) -> String {
    let base = app_url.trim_end_matches('/');
    format!("{base}/authentification/login")
}

/// Formats the Telegram HTML confirmation message after successful student account acquisition.
pub fn format_acquisition_success_message(
    outcome: &AccountAcquisitionOutcome,
    app_url: &str,
    system_name: &str,
    password_msg_deleted: bool,
) -> String {
    let login_url = build_login_url(app_url);
    let escaped_name = html::escape(&outcome.user_name);
    let escaped_nim = html::escape(&outcome.student_code);
    let escaped_email = html::escape(&outcome.email);
    let escaped_system = html::escape(system_name);
    let escaped_url = html::escape(&login_url);

    let delete_reminder = if password_msg_deleted {
        "\n🔒 Pesan kata sandi Anda telah dihapus dari chat ini."
    } else {
        "\n⚠️ Demi keamanan, silakan hapus pesan kata sandi yang baru saja Anda kirim dari riwayat chat ini."
    };

    format!(
        "🎉 <b>Akuisisi Akun Berhasil — {escaped_system}</b>\n\n\
        Selamat datang, <b>{escaped_name}</b> (NIM: <code>{escaped_nim}</code>).\n\
        Akun mahasiswa Anda kini aktif dan siap digunakan untuk masuk.\n\n\
        <b>Email Login:</b> <code>{escaped_email}</code>\n\
        <b>Halaman Login:</b> <a href=\"{escaped_url}\">Buka Halaman Login</a>\n\n\
        ✅ Akun Telegram ini otomatis tertaut dengan akun Anda. Jika suatu saat lupa kata sandi, cukup kirim /reset.{delete_reminder}"
    )
}

/// Formats the Telegram HTML message when an acquisition attempt matches an existing user
/// account whose registered phone number matches the shared Telegram contact.
pub fn format_existing_account_reset_message(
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

    let linked_notice = if outcome.telegram_linked_now {
        "\n✅ Akun Telegram ini kini tertaut dengan akun Anda. Lain kali cukup kirim /reset langsung."
    } else {
        ""
    };

    format!(
        "ℹ️ <b>Akun Sudah Terdaftar — {escaped_system}</b>\n\n\
        Halo <b>{escaped_name}</b>,\n\
        Akun Anda (<code>{escaped_email}</code>) sudah ada di sistem dan nomor Telegram Anda cocok dengan data terdaftar.\n\
        Berikut token untuk mengatur ulang kata sandi Anda:\n\n\
        <b>Token Reset Anda</b> (ketuk untuk menyalin):\n\
        <code>{escaped_token}</code>\n\n\
        <b>Tautan Reset Password:</b>\n\
        <a href=\"{escaped_url}\">Buka Halaman Reset Password</a>\n\n\
        ⏱ Token ini hanya berlaku selama <b>1 jam</b>.\n\
        ⚠️ Jangan bagikan token ini kepada siapa pun.{linked_notice}"
    )
}
