use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::{Duration, Utc};
use sea_orm::{DatabaseBackend, MockDatabase};
use uuid::Uuid;

use xsia_xarx::config::telegram::TelegramConfig;
use xsia_xarx::library::crypto;
use xsia_xarx::models::auth::user;
use xsia_xarx::models::contact::master::{owner_types, phones};
use xsia_xarx::models::preference::telegram_bots;
use xsia_xarx::services::messenger::telegram::{
    PasswordResetOutcome, TelegramRecoveryError, build_reset_url, canonical_phone,
    format_reset_message, normalize_and_validate_email, phones_match,
    request_password_reset_by_telegram, request_password_reset_by_telegram_id,
};

const SAMPLE_TELEGRAM_ID: i64 = 5_123_456_789;

fn set_key() {
    // SAFETY: every test in this file sets the same value, so concurrent writes agree.
    unsafe { std::env::set_var("APP_ENCRYPTION_KEY", STANDARD.encode([9u8; 32])) };
}

fn sample_user(
    individual_id: Uuid,
    reset_sent_at: Option<chrono::NaiveDateTime>,
    telegram_id: Option<i64>,
) -> user::Model {
    let now = Utc::now().naive_utc();
    user::Model {
        id: Uuid::new_v4(),
        pid: Uuid::new_v4(),
        email: "mahasiswa@unpacti.ac.id".to_string(),
        password: "hashed-password".to_string(),
        api_key: "api-key-123".to_string(),
        name: "Budi Santoso".to_string(),
        individual_id,
        is_active: true,
        current_role_id: None,
        reset_token: None,
        reset_sent_at,
        email_verification_token: None,
        email_verification_sent_at: None,
        email_verified_at: Some(now),
        magic_link_token: None,
        magic_link_expiration: None,
        telegram_id,
        telegram_linked_at: telegram_id.map(|_| now),
        created_at: now,
        updated_at: now,
        deleted_at: None,
        created_by: None,
        updated_by: None,
    }
}

fn sample_phone(individual_id: Uuid, phone_number: &str) -> phones::Model {
    phones::Model {
        id: Uuid::new_v4(),
        phone_number: phone_number.to_string(),
        phone_type_id: None,
        phoneable_id: individual_id,
        phoneable_type: owner_types::INDIVIDUAL.to_string(),
        created_at: None,
        updated_at: None,
        deleted_at: None,
        sync_at: None,
        created_by: None,
        updated_by: None,
    }
}

#[test]
fn phone_normalization_matches_indonesian_and_international_formats() {
    assert_eq!(
        canonical_phone("0812-3456-7890").as_deref(),
        Some("6281234567890")
    );
    assert_eq!(
        canonical_phone("+62 812 3456 7890").as_deref(),
        Some("6281234567890")
    );
    assert_eq!(
        canonical_phone("006281234567890").as_deref(),
        Some("6281234567890")
    );
    assert!(phones_match("081234567890", "+6281234567890"));
    assert!(phones_match("62812-3456-7890", "0812 3456 7890"));
    assert!(!phones_match("081234567890", "081234567899"));
    assert_eq!(canonical_phone("123"), None);
}

#[test]
fn email_normalization_trims_lowercases_and_validates() {
    assert_eq!(
        normalize_and_validate_email("  Mahasiswa@Unpacti.ac.id ").as_deref(),
        Some("mahasiswa@unpacti.ac.id")
    );
    assert_eq!(normalize_and_validate_email("not-an-email"), None);
    assert_eq!(normalize_and_validate_email("   "), None);
}

#[test]
fn reset_message_formats_link_and_escapes_html() {
    let outcome = PasswordResetOutcome {
        user_id: Uuid::new_v4(),
        user_name: "<Budi & Ani>".to_string(),
        email: "budi@unpacti.ac.id".to_string(),
        reset_token: "tok-123-abc".to_string(),
        telegram_linked_now: true,
    };

    let url = build_reset_url(
        "https://sia.example.ac.id/",
        &outcome.reset_token,
        &outcome.email,
    );
    assert_eq!(
        url,
        "https://sia.example.ac.id/authentification/password-reset?token=tok-123-abc&email=budi%40unpacti.ac.id"
    );

    let msg = format_reset_message(&outcome, "https://sia.example.ac.id", "SIA <Kampus>");
    assert!(msg.contains("&lt;Budi &amp; Ani&gt;"));
    assert!(msg.contains("SIA &lt;Kampus&gt;"));
    assert!(msg.contains("<code>tok-123-abc</code>"));
    assert!(msg.contains("token=tok-123-abc&amp;email=budi%40unpacti.ac.id"));
    assert!(msg.contains("tertaut"));
}

#[tokio::test]
async fn telegram_config_from_db_decrypts_bot_token() {
    set_key();
    let record = telegram_bots::Model {
        id: Uuid::new_v4(),
        name: "tritunas_bot".to_string(),
        username: "@bendo01_tritunas_bot".to_string(),
        bot_token: crypto::encrypt("123456:ABC-DEF").unwrap(),
        is_active: true,
        created_at: None,
        updated_at: None,
        deleted_at: None,
        sync_at: None,
        created_by: None,
        updated_by: None,
    };

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([vec![record]])
        .into_connection();

    let cfg = TelegramConfig::from_db(&db)
        .await
        .unwrap()
        .expect("active telegram bot config");

    assert_eq!(cfg.name, "tritunas_bot");
    assert_eq!(cfg.username, "bendo01_tritunas_bot");
    assert_eq!(cfg.bot_token, "123456:ABC-DEF");
    assert!(cfg.is_configured());
}

#[tokio::test]
async fn telegram_config_from_db_returns_none_without_record() {
    set_key();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([Vec::<telegram_bots::Model>::new()])
        .into_connection();

    assert!(TelegramConfig::from_db(&db).await.unwrap().is_none());
}

#[tokio::test]
async fn request_password_reset_links_telegram_id_on_first_verification() {
    let individual_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();
    let existing = sample_user(individual_id, None, None);
    let mut updated = existing.clone();
    updated.reset_token = Some("issued-token".to_string());
    updated.reset_sent_at = Some(now);
    updated.telegram_id = Some(SAMPLE_TELEGRAM_ID);
    updated.telegram_linked_at = Some(now);

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        // 1. find user by email
        .append_query_results([vec![existing.clone()]])
        // 2. find phones for individual
        .append_query_results([vec![sample_phone(individual_id, "0812-3456-7890")]])
        // 3. check telegram_id not bound to another user
        .append_query_results([Vec::<user::Model>::new()])
        // 4. update user with reset_token + telegram_id + telegram_linked_at
        .append_query_results([vec![updated]])
        .into_connection();

    let outcome = request_password_reset_by_telegram(
        &db,
        "Mahasiswa@unpacti.ac.id",
        "+62 812 3456 7890",
        SAMPLE_TELEGRAM_ID,
        now,
    )
    .await
    .expect("should issue reset token and link telegram_id");

    assert_eq!(outcome.user_id, existing.id);
    assert_eq!(outcome.email, "mahasiswa@unpacti.ac.id");
    assert_eq!(outcome.user_name, "Budi Santoso");
    assert!(outcome.telegram_linked_now);
    assert!(Uuid::parse_str(&outcome.reset_token).is_ok());
}

#[tokio::test]
async fn request_password_reset_by_telegram_id_recognizes_linked_user() {
    let individual_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();
    let existing = sample_user(individual_id, None, Some(SAMPLE_TELEGRAM_ID));
    let mut updated = existing.clone();
    updated.reset_token = Some("issued-token".to_string());
    updated.reset_sent_at = Some(now);

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([vec![existing.clone()]])
        .append_query_results([vec![updated]])
        .into_connection();

    let outcome = request_password_reset_by_telegram_id(&db, SAMPLE_TELEGRAM_ID, now)
        .await
        .expect("query should succeed")
        .expect("linked user should be recognized");

    assert_eq!(outcome.user_id, existing.id);
    assert_eq!(outcome.email, "mahasiswa@unpacti.ac.id");
    assert!(!outcome.telegram_linked_now);
    assert!(Uuid::parse_str(&outcome.reset_token).is_ok());
}

#[tokio::test]
async fn request_password_reset_by_telegram_id_returns_none_when_unlinked() {
    let now = Utc::now().naive_utc();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([Vec::<user::Model>::new()])
        .into_connection();

    let res = request_password_reset_by_telegram_id(&db, SAMPLE_TELEGRAM_ID, now)
        .await
        .expect("query should succeed");

    assert!(res.is_none());
}

#[tokio::test]
async fn request_password_reset_rejects_different_telegram_id_for_already_linked_user() {
    let individual_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();
    let existing = sample_user(individual_id, None, Some(SAMPLE_TELEGRAM_ID));

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([vec![existing]])
        .into_connection();

    let err = request_password_reset_by_telegram(
        &db,
        "mahasiswa@unpacti.ac.id",
        "+6281234567890",
        9_999_999_999,
        now,
    )
    .await
    .expect_err("another telegram account must not hijack an already-linked user");

    assert!(matches!(err, TelegramRecoveryError::VerificationFailed));
}

#[tokio::test]
async fn request_password_reset_rejects_telegram_id_already_bound_to_other_user() {
    let individual_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();
    let existing = sample_user(individual_id, None, None);
    let other_user = sample_user(Uuid::new_v4(), None, Some(SAMPLE_TELEGRAM_ID));

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([vec![existing]])
        .append_query_results([vec![sample_phone(individual_id, "081234567890")]])
        .append_query_results([vec![other_user]])
        .into_connection();

    let err = request_password_reset_by_telegram(
        &db,
        "mahasiswa@unpacti.ac.id",
        "+6281234567890",
        SAMPLE_TELEGRAM_ID,
        now,
    )
    .await
    .expect_err("telegram_id already bound to another user must be rejected");

    assert!(matches!(err, TelegramRecoveryError::VerificationFailed));
}

#[tokio::test]
async fn request_password_reset_fails_when_phone_does_not_match() {
    let individual_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();
    let existing = sample_user(individual_id, None, None);

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([vec![existing]])
        .append_query_results([vec![sample_phone(individual_id, "081234567890")]])
        .into_connection();

    let err = request_password_reset_by_telegram(
        &db,
        "mahasiswa@unpacti.ac.id",
        "+6289999999999",
        SAMPLE_TELEGRAM_ID,
        now,
    )
    .await
    .expect_err("mismatched phone must fail");

    assert!(matches!(err, TelegramRecoveryError::VerificationFailed));
}

#[tokio::test]
async fn request_password_reset_fails_when_user_not_found() {
    let now = Utc::now().naive_utc();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([Vec::<user::Model>::new()])
        .into_connection();

    let err = request_password_reset_by_telegram(
        &db,
        "missing@unpacti.ac.id",
        "+6281234567890",
        SAMPLE_TELEGRAM_ID,
        now,
    )
    .await
    .expect_err("unknown user must fail");

    assert!(matches!(err, TelegramRecoveryError::VerificationFailed));
}

#[tokio::test]
async fn request_password_reset_enforces_cooldown() {
    let individual_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();
    let recent = now - Duration::seconds(20);
    let existing = sample_user(individual_id, Some(recent), None);

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([vec![existing]])
        .append_query_results([vec![sample_phone(individual_id, "6281234567890")]])
        .into_connection();

    let err = request_password_reset_by_telegram(
        &db,
        "mahasiswa@unpacti.ac.id",
        "081234567890",
        SAMPLE_TELEGRAM_ID,
        now,
    )
    .await
    .expect_err("cooldown must reject rapid retries");

    match err {
        TelegramRecoveryError::Cooldown { retry_after_secs } => {
            assert!((39..=41).contains(&retry_after_secs));
        }
        other => panic!("expected Cooldown, got {other:?}"),
    }
}
