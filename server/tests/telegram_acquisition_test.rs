use chrono::{Duration, NaiveDate, Utc};
use sea_orm::{DatabaseBackend, MockDatabase};
use uuid::Uuid;

use xsia_xarx::models::academic::student::master::students;
use xsia_xarx::models::auth::{role, user};
use xsia_xarx::models::contact::master::{owner_types, phones};
use xsia_xarx::models::institution::master::units;
use xsia_xarx::models::institution::reference::position_type;
use xsia_xarx::models::person::master::individual;
use xsia_xarx::services::messenger::telegram::{
    AccountAcquisitionOutcome, PasswordResetOutcome, STUDENT_POSITION_TYPE_NAME,
    STUDENT_ROLEABLE_TYPE, StudentAcquisitionCheck, TelegramAcquisitionError,
    acquire_student_account_by_telegram, build_login_url, format_acquisition_success_message,
    format_existing_account_reset_message, normalize_identifier, validate_acquisition_password,
    verify_student_for_telegram_acquisition,
};

const SAMPLE_TELEGRAM_ID: i64 = 5_123_456_789;
const SAMPLE_NIK: &str = "7371010101010001";
const SAMPLE_NIM: &str = "2024TI001";

fn sample_individual(id: Uuid) -> individual::Model {
    let now = Utc::now().naive_utc();
    individual::Model {
        id,
        code: SAMPLE_NIK.to_string(),
        name: "Siti Rahmawati".to_string(),
        front_title: None,
        last_title: None,
        birth_date: NaiveDate::from_ymd_opt(2004, 5, 12).unwrap(),
        birth_place: "Makassar".to_string(),
        gender_id: Uuid::nil(),
        religion_id: Uuid::nil(),
        occupation_id: Uuid::nil(),
        education_id: Uuid::nil(),
        income_id: Uuid::nil(),
        identification_type_id: Uuid::nil(),
        marital_status_id: Uuid::nil(),
        profession_id: Uuid::nil(),
        age_classification_id: Uuid::nil(),
        is_special_need: false,
        is_social_protection_card_recipient: false,
        is_deceased: false,
        created_at: Some(now),
        updated_at: Some(now),
        deleted_at: None,
        sync_at: None,
        created_by: None,
        updated_by: None,
    }
}

fn sample_student(id: Uuid, individual_id: Uuid, unit_id: Uuid) -> students::Model {
    let now = Utc::now().naive_utc();
    students::Model {
        id,
        code: SAMPLE_NIM.to_string(),
        name: "Siti Rahmawati".to_string(),
        selection_type_id: Uuid::nil(),
        registered: NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(),
        individual_id,
        status_id: Uuid::nil(),
        unit_id,
        academic_year_id: Uuid::nil(),
        registration_id: Uuid::nil(),
        nisn: None,
        resign_status_id: Uuid::nil(),
        concentration_id: Uuid::nil(),
        curriculum_id: Uuid::nil(),
        class_code_id: Uuid::nil(),
        transfer_code: None,
        transfer_unit_id: Uuid::nil(),
        id_mahasiswa: None,
        id_registrasi_mahasiswa: None,
        finance_fee: None,
        finance_id: None,
        created_at: Some(now),
        updated_at: Some(now),
        deleted_at: None,
        sync_at: None,
        created_by: None,
        updated_by: None,
    }
}

fn sample_unit(id: Uuid, institution_id: Uuid) -> units::Model {
    let now = Utc::now().naive_utc();
    units::Model {
        id,
        code: Some("TI".to_string()),
        name: Some("Teknik Informatika".to_string()),
        is_active: true,
        unit_type_id: Uuid::nil(),
        institution_id,
        parent_id: None,
        education_id: Uuid::nil(),
        feeder_id: None,
        lft: None,
        rght: None,
        created_at: Some(now),
        updated_at: Some(now),
        sync_at: None,
        deleted_at: None,
        created_by: None,
        updated_by: None,
    }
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
        email: "siti@unpacti.ac.id".to_string(),
        password: "hashed-password".to_string(),
        api_key: "api-key-123".to_string(),
        name: "Siti Rahmawati".to_string(),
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

fn sample_position_type(id: Uuid) -> position_type::Model {
    let now = Utc::now().naive_utc();
    position_type::Model {
        id,
        code: 10,
        alphabet_code: "MHS".to_string(),
        name: STUDENT_POSITION_TYPE_NAME.to_string(),
        created_at: now,
        updated_at: now,
        deleted_at: None,
        sync_at: None,
        created_by: None,
        updated_by: None,
    }
}

fn sample_role(user_id: Uuid, position_type_id: Uuid, student_id: Uuid) -> role::Model {
    let now = Utc::now().naive_utc();
    role::Model {
        id: Uuid::new_v4(),
        name: STUDENT_POSITION_TYPE_NAME.to_string(),
        user_id: Some(user_id),
        position_type_id: Some(position_type_id),
        roleable_id: Some(student_id),
        roleable_type: Some(STUDENT_ROLEABLE_TYPE.to_string()),
        created_at: now,
        updated_at: now,
        deleted_at: None,
        sync_at: None,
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
fn identifier_and_password_validation_rules() {
    assert_eq!(
        normalize_identifier("  2024TI001  ").as_deref(),
        Some("2024TI001")
    );
    assert_eq!(normalize_identifier("   "), None);
    assert_eq!(normalize_identifier("abc\ndef"), None);
    assert_eq!(normalize_identifier(&"1".repeat(65)), None);

    assert!(validate_acquisition_password("rahasia123").is_ok());
    assert!(validate_acquisition_password("123456").is_ok());
    assert!(validate_acquisition_password("12345").is_err());
    assert!(validate_acquisition_password("      ").is_err());
    assert!(validate_acquisition_password("abc\ndefg").is_err());
    assert!(validate_acquisition_password(&"a".repeat(129)).is_err());
}

#[test]
fn acquisition_and_existing_account_messages_escape_html_and_build_links() {
    assert_eq!(
        build_login_url("https://sia.example.ac.id/"),
        "https://sia.example.ac.id/authentification/login"
    );

    let outcome = AccountAcquisitionOutcome {
        user_id: Uuid::new_v4(),
        role_id: Uuid::new_v4(),
        individual_id: Uuid::new_v4(),
        student_id: Uuid::new_v4(),
        user_name: "<Siti & Budi>".to_string(),
        student_code: "2024<TI>01".to_string(),
        email: "siti@unpacti.ac.id".to_string(),
        phone_number: "6281234567890".to_string(),
        phone_saved: true,
    };

    let msg_deleted = format_acquisition_success_message(
        &outcome,
        "https://sia.example.ac.id/",
        "SIA <Kampus>",
        true,
    );
    assert!(msg_deleted.contains("&lt;Siti &amp; Budi&gt;"));
    assert!(msg_deleted.contains("2024&lt;TI&gt;01"));
    assert!(msg_deleted.contains("SIA &lt;Kampus&gt;"));
    assert!(msg_deleted.contains("https://sia.example.ac.id/authentification/login"));
    assert!(msg_deleted.contains("telah dihapus"));

    let msg_not_deleted = format_acquisition_success_message(
        &outcome,
        "https://sia.example.ac.id",
        "SIA Kampus",
        false,
    );
    assert!(msg_not_deleted.contains("silakan hapus pesan kata sandi"));

    let reset = PasswordResetOutcome {
        user_id: Uuid::new_v4(),
        user_name: "<Siti>".to_string(),
        email: "siti@unpacti.ac.id".to_string(),
        reset_token: "tok-999".to_string(),
        telegram_linked_now: true,
    };
    let existing_msg =
        format_existing_account_reset_message(&reset, "https://sia.example.ac.id/", "SIA <Kampus>");
    assert!(existing_msg.contains("&lt;Siti&gt;"));
    assert!(existing_msg.contains("<code>tok-999</code>"));
    assert!(existing_msg.contains("token=tok-999&amp;email=siti%40unpacti.ac.id"));
    assert!(existing_msg.contains("tertaut"));
}

#[tokio::test]
async fn verify_student_ready_to_create_when_no_user_exists() {
    let individual_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let institution_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        // 1. check telegram_id not linked
        .append_query_results([Vec::<user::Model>::new()])
        // 2. find individual by NIK
        .append_query_results([vec![sample_individual(individual_id)]])
        // 3. find student by NIM
        .append_query_results([vec![sample_student(student_id, individual_id, unit_id)]])
        // 4. find unit
        .append_query_results([vec![sample_unit(unit_id, institution_id)]])
        // 5. check existing user by individual_id
        .append_query_results([Vec::<user::Model>::new()])
        .into_connection();

    let check = verify_student_for_telegram_acquisition(
        &db,
        SAMPLE_NIK,
        "2024ti001",
        "+62 812-3456-7890",
        SAMPLE_TELEGRAM_ID,
        Some(institution_id),
        now,
    )
    .await
    .expect("student should be ready for acquisition");

    match check {
        StudentAcquisitionCheck::ReadyToCreate(verified) => {
            assert_eq!(verified.individual_id, individual_id);
            assert_eq!(verified.student_id, student_id);
            assert_eq!(verified.individual_name, "Siti Rahmawati");
            assert_eq!(verified.student_code, SAMPLE_NIM);
            assert_eq!(verified.canonical_phone, "6281234567890");
        }
        other => panic!("expected ReadyToCreate, got {other:?}"),
    }
}

#[tokio::test]
async fn verify_student_rejects_mismatched_institution() {
    let individual_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let unit_institution_id = Uuid::new_v4();
    let expected_institution_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([Vec::<user::Model>::new()])
        .append_query_results([vec![sample_individual(individual_id)]])
        .append_query_results([vec![sample_student(student_id, individual_id, unit_id)]])
        .append_query_results([vec![sample_unit(unit_id, unit_institution_id)]])
        .into_connection();

    let err = verify_student_for_telegram_acquisition(
        &db,
        SAMPLE_NIK,
        SAMPLE_NIM,
        "+6281234567890",
        SAMPLE_TELEGRAM_ID,
        Some(expected_institution_id),
        now,
    )
    .await
    .expect_err("wrong institution must fail verification");

    assert!(matches!(err, TelegramAcquisitionError::VerificationFailed));
}

#[tokio::test]
async fn verify_student_rejects_student_belonging_to_different_individual() {
    let individual_id = Uuid::new_v4();
    let other_individual_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([Vec::<user::Model>::new()])
        .append_query_results([vec![sample_individual(individual_id)]])
        .append_query_results([vec![sample_student(
            student_id,
            other_individual_id,
            unit_id,
        )]])
        .into_connection();

    let err = verify_student_for_telegram_acquisition(
        &db,
        SAMPLE_NIK,
        SAMPLE_NIM,
        "+6281234567890",
        SAMPLE_TELEGRAM_ID,
        None,
        now,
    )
    .await
    .expect_err("mismatched student individual_id must fail");

    assert!(matches!(err, TelegramAcquisitionError::VerificationFailed));
}

#[tokio::test]
async fn verify_student_rejects_already_linked_telegram_account() {
    let now = Utc::now().naive_utc();
    let linked_user = sample_user(Uuid::new_v4(), None, Some(SAMPLE_TELEGRAM_ID));

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([vec![linked_user]])
        .into_connection();

    let err = verify_student_for_telegram_acquisition(
        &db,
        SAMPLE_NIK,
        SAMPLE_NIM,
        "+6281234567890",
        SAMPLE_TELEGRAM_ID,
        None,
        now,
    )
    .await
    .expect_err("already linked Telegram account must be rejected");

    assert!(matches!(
        err,
        TelegramAcquisitionError::TelegramAlreadyLinked
    ));
}

#[tokio::test]
async fn verify_student_links_and_issues_reset_when_existing_user_and_phone_matches() {
    let individual_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let institution_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();

    let existing = sample_user(individual_id, None, None);
    let mut updated = existing.clone();
    updated.reset_token = Some("issued-reset-token".to_string());
    updated.reset_sent_at = Some(now);
    updated.telegram_id = Some(SAMPLE_TELEGRAM_ID);
    updated.telegram_linked_at = Some(now);

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        // 1. telegram_id not linked yet
        .append_query_results([Vec::<user::Model>::new()])
        // 2. individual
        .append_query_results([vec![sample_individual(individual_id)]])
        // 3. student
        .append_query_results([vec![sample_student(student_id, individual_id, unit_id)]])
        // 4. unit
        .append_query_results([vec![sample_unit(unit_id, institution_id)]])
        // 5. existing user for individual
        .append_query_results([vec![existing.clone()]])
        // 6. registered phones for individual
        .append_query_results([vec![sample_phone(individual_id, "0812-3456-7890")]])
        // 7. update user with reset_token + telegram_id
        .append_query_results([vec![updated]])
        .into_connection();

    let check = verify_student_for_telegram_acquisition(
        &db,
        SAMPLE_NIK,
        SAMPLE_NIM,
        "+62 812 3456 7890",
        SAMPLE_TELEGRAM_ID,
        Some(institution_id),
        now,
    )
    .await
    .expect("matching existing account should link Telegram and issue reset token");

    match check {
        StudentAcquisitionCheck::ExistingAccountReset(outcome) => {
            assert_eq!(outcome.user_id, existing.id);
            assert_eq!(outcome.email, "siti@unpacti.ac.id");
            assert!(outcome.telegram_linked_now);
            assert!(Uuid::parse_str(&outcome.reset_token).is_ok());
        }
        other => panic!("expected ExistingAccountReset, got {other:?}"),
    }
}

#[tokio::test]
async fn verify_student_rejects_existing_user_when_phone_does_not_match() {
    let individual_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let institution_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();
    let existing = sample_user(individual_id, None, None);

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([Vec::<user::Model>::new()])
        .append_query_results([vec![sample_individual(individual_id)]])
        .append_query_results([vec![sample_student(student_id, individual_id, unit_id)]])
        .append_query_results([vec![sample_unit(unit_id, institution_id)]])
        .append_query_results([vec![existing]])
        .append_query_results([vec![sample_phone(individual_id, "0812-3456-7890")]])
        .into_connection();

    let err = verify_student_for_telegram_acquisition(
        &db,
        SAMPLE_NIK,
        SAMPLE_NIM,
        "+6289999999999",
        SAMPLE_TELEGRAM_ID,
        Some(institution_id),
        now,
    )
    .await
    .expect_err("existing account with non-matching phone must be rejected");

    assert!(matches!(
        err,
        TelegramAcquisitionError::AccountAlreadyExistsNotVerified
    ));
}

#[tokio::test]
async fn verify_student_rejects_existing_user_bound_to_different_telegram_id() {
    let individual_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();
    let existing = sample_user(individual_id, None, Some(9_999_999_999));

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([Vec::<user::Model>::new()])
        .append_query_results([vec![sample_individual(individual_id)]])
        .append_query_results([vec![sample_student(student_id, individual_id, unit_id)]])
        .append_query_results([vec![sample_unit(unit_id, Uuid::new_v4())]])
        .append_query_results([vec![existing]])
        .into_connection();

    let err = verify_student_for_telegram_acquisition(
        &db,
        SAMPLE_NIK,
        SAMPLE_NIM,
        "+6281234567890",
        SAMPLE_TELEGRAM_ID,
        None,
        now,
    )
    .await
    .expect_err("must not hijack existing user already bound to another telegram_id");

    assert!(matches!(
        err,
        TelegramAcquisitionError::AccountAlreadyExistsNotVerified
    ));
}

#[tokio::test]
async fn verify_student_enforces_cooldown_on_existing_account_reset() {
    let individual_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();
    let recent = now - Duration::seconds(20);
    let existing = sample_user(individual_id, Some(recent), None);

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([Vec::<user::Model>::new()])
        .append_query_results([vec![sample_individual(individual_id)]])
        .append_query_results([vec![sample_student(student_id, individual_id, unit_id)]])
        .append_query_results([vec![sample_unit(unit_id, Uuid::new_v4())]])
        .append_query_results([vec![existing]])
        .append_query_results([vec![sample_phone(individual_id, "081234567890")]])
        .into_connection();

    let err = verify_student_for_telegram_acquisition(
        &db,
        SAMPLE_NIK,
        SAMPLE_NIM,
        "+6281234567890",
        SAMPLE_TELEGRAM_ID,
        None,
        now,
    )
    .await
    .expect_err("cooldown must reject rapid reset retries");

    match err {
        TelegramAcquisitionError::Cooldown { retry_after_secs } => {
            assert!((39..=41).contains(&retry_after_secs));
        }
        other => panic!("expected Cooldown, got {other:?}"),
    }
}

#[tokio::test]
async fn acquire_student_account_creates_user_role_and_saves_phone() {
    let individual_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let institution_id = Uuid::new_v4();
    let position_type_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();

    let inserted_user = sample_user(individual_id, None, Some(SAMPLE_TELEGRAM_ID));
    let inserted_role = sample_role(inserted_user.id, position_type_id, student_id);
    let inserted_phone = sample_phone(individual_id, "6281234567890");

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        // 1. telegram_id not linked
        .append_query_results([Vec::<user::Model>::new()])
        // 2. individual
        .append_query_results([vec![sample_individual(individual_id)]])
        // 3. student
        .append_query_results([vec![sample_student(student_id, individual_id, unit_id)]])
        // 4. unit
        .append_query_results([vec![sample_unit(unit_id, institution_id)]])
        // 5. no existing user for individual
        .append_query_results([Vec::<user::Model>::new()])
        // 6. email available
        .append_query_results([Vec::<user::Model>::new()])
        // 7. Mahasiswa position_type
        .append_query_results([vec![sample_position_type(position_type_id)]])
        // 8. insert auth.users
        .append_query_results([vec![inserted_user]])
        // 9. insert auth.roles
        .append_query_results([vec![inserted_role]])
        // 10. existing phones for individual (empty)
        .append_query_results([Vec::<phones::Model>::new()])
        // 11. insert contact_master.phones
        .append_query_results([vec![inserted_phone]])
        .into_connection();

    let outcome = acquire_student_account_by_telegram(
        &db,
        SAMPLE_NIK,
        SAMPLE_NIM,
        "  Siti.Baru@Unpacti.ac.id ",
        "password123",
        "+62 812-3456-7890",
        SAMPLE_TELEGRAM_ID,
        Some(institution_id),
        now,
    )
    .await
    .expect("student account acquisition should succeed");

    assert_eq!(outcome.individual_id, individual_id);
    assert_eq!(outcome.student_id, student_id);
    assert_eq!(outcome.user_name, "Siti Rahmawati");
    assert_eq!(outcome.student_code, SAMPLE_NIM);
    assert_eq!(outcome.email, "siti.baru@unpacti.ac.id");
    assert_eq!(outcome.phone_number, "6281234567890");
    assert!(outcome.phone_saved);
}

#[tokio::test]
async fn acquire_student_account_skips_phone_insert_when_already_registered() {
    let individual_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let institution_id = Uuid::new_v4();
    let position_type_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();

    let inserted_user = sample_user(individual_id, None, Some(SAMPLE_TELEGRAM_ID));
    let inserted_role = sample_role(inserted_user.id, position_type_id, student_id);

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([Vec::<user::Model>::new()])
        .append_query_results([vec![sample_individual(individual_id)]])
        .append_query_results([vec![sample_student(student_id, individual_id, unit_id)]])
        .append_query_results([vec![sample_unit(unit_id, institution_id)]])
        .append_query_results([Vec::<user::Model>::new()])
        .append_query_results([Vec::<user::Model>::new()])
        .append_query_results([vec![sample_position_type(position_type_id)]])
        .append_query_results([vec![inserted_user]])
        .append_query_results([vec![inserted_role]])
        // Existing phone in local 08xx format matches +628xx -> should not insert duplicate
        .append_query_results([vec![sample_phone(individual_id, "0812-3456-7890")]])
        .into_connection();

    let outcome = acquire_student_account_by_telegram(
        &db,
        SAMPLE_NIK,
        SAMPLE_NIM,
        "siti.baru@unpacti.ac.id",
        "password123",
        "+6281234567890",
        SAMPLE_TELEGRAM_ID,
        Some(institution_id),
        now,
    )
    .await
    .expect("student account acquisition should succeed without duplicating phone");

    assert!(!outcome.phone_saved);
}

#[tokio::test]
async fn acquire_student_account_rejects_duplicate_email() {
    let individual_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let institution_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();
    let other_user = sample_user(Uuid::new_v4(), None, None);

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([Vec::<user::Model>::new()])
        .append_query_results([vec![sample_individual(individual_id)]])
        .append_query_results([vec![sample_student(student_id, individual_id, unit_id)]])
        .append_query_results([vec![sample_unit(unit_id, institution_id)]])
        .append_query_results([Vec::<user::Model>::new()])
        // Email already used by another user
        .append_query_results([vec![other_user]])
        .into_connection();

    let err = acquire_student_account_by_telegram(
        &db,
        SAMPLE_NIK,
        SAMPLE_NIM,
        "siti@unpacti.ac.id",
        "password123",
        "+6281234567890",
        SAMPLE_TELEGRAM_ID,
        Some(institution_id),
        now,
    )
    .await
    .expect_err("duplicate email must be rejected");

    assert!(matches!(err, TelegramAcquisitionError::EmailAlreadyInUse));
}

#[tokio::test]
async fn acquire_student_account_rejects_short_password() {
    let now = Utc::now().naive_utc();
    let db = MockDatabase::new(DatabaseBackend::Postgres).into_connection();

    let err = acquire_student_account_by_telegram(
        &db,
        SAMPLE_NIK,
        SAMPLE_NIM,
        "siti@unpacti.ac.id",
        "12345",
        "+6281234567890",
        SAMPLE_TELEGRAM_ID,
        None,
        now,
    )
    .await
    .expect_err("short password must be rejected");

    assert!(matches!(err, TelegramAcquisitionError::InvalidPassword(_)));
}

#[tokio::test]
async fn acquire_student_account_errors_when_position_type_missing() {
    let individual_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let now = Utc::now().naive_utc();

    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([Vec::<user::Model>::new()])
        .append_query_results([vec![sample_individual(individual_id)]])
        .append_query_results([vec![sample_student(student_id, individual_id, unit_id)]])
        .append_query_results([vec![sample_unit(unit_id, Uuid::new_v4())]])
        .append_query_results([Vec::<user::Model>::new()])
        .append_query_results([Vec::<user::Model>::new()])
        // No "Mahasiswa" position_type found
        .append_query_results([Vec::<position_type::Model>::new()])
        .into_connection();

    let err = acquire_student_account_by_telegram(
        &db,
        SAMPLE_NIK,
        SAMPLE_NIM,
        "siti@unpacti.ac.id",
        "password123",
        "+6281234567890",
        SAMPLE_TELEGRAM_ID,
        None,
        now,
    )
    .await
    .expect_err("missing Mahasiswa position_type must fail before inserting user");

    assert!(matches!(
        err,
        TelegramAcquisitionError::PositionTypeNotFound
    ));
}
