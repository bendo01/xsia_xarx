use chrono::Utc;
use salvo::prelude::*;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, IntoActiveModel,
    PaginatorTrait, QueryFilter, QueryOrder, Set,
};
use uuid::Uuid;
use validator::Validate;

use crate::dtos::feeder::master::perkuliahan_mahasiswa::{
    CreatePerkuliahanMahasiswaRequest, PerkuliahanMahasiswaQuery, PerkuliahanMahasiswaResponse, PaginatedPerkuliahanMahasiswaResponse,
    UpdatePerkuliahanMahasiswaRequest,
};
use crate::dtos::common::reference::MessageResponse;
use crate::models::feeder::master::perkuliahan_mahasiswa as entity_mod;
use crate::middleware::auth::auth_user_id;

#[endpoint(tags("Feeder - Master - PerkuliahanMahasiswa"), status_codes(200, 500))]
pub async fn index(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<PaginatedPerkuliahanMahasiswaResponse>, StatusError> {
    let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
        StatusError::internal_server_error().brief("Database connection missing")
    })?;

    let query: PerkuliahanMahasiswaQuery = req.parse_queries().unwrap_or_default();
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(10);

    let select = entity_mod::Entity::find().filter(entity_mod::Column::DeletedAt.is_null());

    let paginator = select
        .order_by_asc(entity_mod::Column::Id)
        .paginate(db, page_size);

    let total = paginator.num_items().await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;
    let total_pages = (total as f64 / page_size as f64).ceil() as u64;

    let items = paginator.fetch_page(page.saturating_sub(1)).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

    let data = items.into_iter().map(|item| PerkuliahanMahasiswaResponse {
            id: item.id,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,
            id_registrasi_mahasiswa: item.id_registrasi_mahasiswa,
            nim: item.nim,
            nama_mahasiswa: item.nama_mahasiswa,
            angkatan: item.angkatan,
            id_prodi: item.id_prodi,
            nama_program_studi: item.nama_program_studi,
            id_periode_masuk: item.id_periode_masuk,
            id_semester: item.id_semester,
            nama_semester: item.nama_semester,
            id_status_mahasiswa: item.id_status_mahasiswa,
            nama_status_mahasiswa: item.nama_status_mahasiswa,
            ips: item.ips,
            ipk: item.ipk,
            sks_semester: item.sks_semester,
            sks_total: item.sks_total,
            biaya_kuliah_smt: item.biaya_kuliah_smt,
            id_pembiayaan: item.id_pembiayaan,
            status_sync: item.status_sync,

    }).collect();

    Ok(Json(PaginatedPerkuliahanMahasiswaResponse {
        data,
        total,
        page,
        page_size,
        total_pages,
    }))
}

#[endpoint(tags("Feeder - Master - PerkuliahanMahasiswa"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn show(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<PerkuliahanMahasiswaResponse>, StatusError> {
    let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
        StatusError::internal_server_error().brief("Database connection missing")
    })?;

    let id_str = req.param::<String>("id").ok_or_else(|| StatusError::bad_request().brief("Missing parameter id"))?;
    let id = Uuid::parse_str(&id_str).map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

    let item = entity_mod::Entity::find_by_id(id)
        .filter(entity_mod::Column::DeletedAt.is_null())
        .one(db)
        .await
        .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
        .ok_or_else(|| StatusError::not_found().brief("PerkuliahanMahasiswa not found"))?;

    Ok(Json(PerkuliahanMahasiswaResponse {
            id: item.id,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,
            id_registrasi_mahasiswa: item.id_registrasi_mahasiswa,
            nim: item.nim,
            nama_mahasiswa: item.nama_mahasiswa,
            angkatan: item.angkatan,
            id_prodi: item.id_prodi,
            nama_program_studi: item.nama_program_studi,
            id_periode_masuk: item.id_periode_masuk,
            id_semester: item.id_semester,
            nama_semester: item.nama_semester,
            id_status_mahasiswa: item.id_status_mahasiswa,
            nama_status_mahasiswa: item.nama_status_mahasiswa,
            ips: item.ips,
            ipk: item.ipk,
            sks_semester: item.sks_semester,
            sks_total: item.sks_total,
            biaya_kuliah_smt: item.biaya_kuliah_smt,
            id_pembiayaan: item.id_pembiayaan,
            status_sync: item.status_sync,

    }))
}#[endpoint(tags("Feeder - Master - PerkuliahanMahasiswa"), status_codes(200, 400, 500))]
pub async fn store(
        req: &mut Request,
        depot: &mut Depot,
) -> Result<Json<PerkuliahanMahasiswaResponse>, StatusError> {
        let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
            StatusError::internal_server_error().brief("Database connection missing")
        })?;

        let payload: CreatePerkuliahanMahasiswaRequest = req.parse_json().await.map_err(|e| {
            StatusError::bad_request().brief(format!("Invalid JSON payload: {}", e))
        })?;

        payload.validate().map_err(|e| StatusError::bad_request().brief(e.to_string()))?;

        let now = Utc::now().naive_utc();
        let new_id = Uuid::new_v4();

        let active_model = entity_mod::ActiveModel {
            id: Set(new_id),
        created_at: Set(Some(now)),
        updated_at: Set(Some(now)),
        deleted_at: Set(None),
        sync_at: Set(None),
        created_by: Set(auth_user_id(depot)),
        updated_by: Set(auth_user_id(depot)),
        id_registrasi_mahasiswa: Set(payload.id_registrasi_mahasiswa),
        nim: Set(payload.nim),
        nama_mahasiswa: Set(payload.nama_mahasiswa),
        angkatan: Set(payload.angkatan),
        id_prodi: Set(payload.id_prodi),
        nama_program_studi: Set(payload.nama_program_studi),
        id_periode_masuk: Set(payload.id_periode_masuk),
        id_semester: Set(payload.id_semester),
        nama_semester: Set(payload.nama_semester),
        id_status_mahasiswa: Set(payload.id_status_mahasiswa),
        nama_status_mahasiswa: Set(payload.nama_status_mahasiswa),
        ips: Set(payload.ips),
        ipk: Set(payload.ipk),
        sks_semester: Set(payload.sks_semester),
        sks_total: Set(payload.sks_total),
        biaya_kuliah_smt: Set(payload.biaya_kuliah_smt),
        id_pembiayaan: Set(payload.id_pembiayaan),
        status_sync: Set(payload.status_sync),
    };

        let item = active_model.insert(db).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        Ok(Json(PerkuliahanMahasiswaResponse {
            id: item.id,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,
            id_registrasi_mahasiswa: item.id_registrasi_mahasiswa,
            nim: item.nim,
            nama_mahasiswa: item.nama_mahasiswa,
            angkatan: item.angkatan,
            id_prodi: item.id_prodi,
            nama_program_studi: item.nama_program_studi,
            id_periode_masuk: item.id_periode_masuk,
            id_semester: item.id_semester,
            nama_semester: item.nama_semester,
            id_status_mahasiswa: item.id_status_mahasiswa,
            nama_status_mahasiswa: item.nama_status_mahasiswa,
            ips: item.ips,
            ipk: item.ipk,
            sks_semester: item.sks_semester,
            sks_total: item.sks_total,
            biaya_kuliah_smt: item.biaya_kuliah_smt,
            id_pembiayaan: item.id_pembiayaan,
            status_sync: item.status_sync,

        }))
}

#[endpoint(tags("Feeder - Master - PerkuliahanMahasiswa"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn update(
        req: &mut Request,
        depot: &mut Depot,
) -> Result<Json<PerkuliahanMahasiswaResponse>, StatusError> {
        let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
            StatusError::internal_server_error().brief("Database connection missing")
        })?;

        let id_str = req.param::<String>("id").ok_or_else(|| StatusError::bad_request().brief("Missing parameter id"))?;
        let id = Uuid::parse_str(&id_str).map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

        let payload: UpdatePerkuliahanMahasiswaRequest = req.parse_json().await.map_err(|e| {
            StatusError::bad_request().brief(format!("Invalid JSON payload: {}", e))
        })?;

        payload.validate().map_err(|e| StatusError::bad_request().brief(e.to_string()))?;

        let existing = entity_mod::Entity::find_by_id(id)
            .filter(entity_mod::Column::DeletedAt.is_null())
            .one(db)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
            .ok_or_else(|| StatusError::not_found().brief("PerkuliahanMahasiswa not found"))?;

        let now = Utc::now().naive_utc();
        let mut active_model = existing.into_active_model();

    if let Some(id_registrasi_mahasiswa) = payload.id_registrasi_mahasiswa {
            active_model.id_registrasi_mahasiswa = Set(Some(id_registrasi_mahasiswa));
        }
    if let Some(nim) = payload.nim {
            active_model.nim = Set(Some(nim));
        }
    if let Some(nama_mahasiswa) = payload.nama_mahasiswa {
            active_model.nama_mahasiswa = Set(Some(nama_mahasiswa));
        }
    if let Some(angkatan) = payload.angkatan {
            active_model.angkatan = Set(Some(angkatan));
        }
    if let Some(id_prodi) = payload.id_prodi {
            active_model.id_prodi = Set(Some(id_prodi));
        }
    if let Some(nama_program_studi) = payload.nama_program_studi {
            active_model.nama_program_studi = Set(Some(nama_program_studi));
        }
    if let Some(id_periode_masuk) = payload.id_periode_masuk {
            active_model.id_periode_masuk = Set(Some(id_periode_masuk));
        }
    if let Some(id_semester) = payload.id_semester {
            active_model.id_semester = Set(Some(id_semester));
        }
    if let Some(nama_semester) = payload.nama_semester {
            active_model.nama_semester = Set(Some(nama_semester));
        }
    if let Some(id_status_mahasiswa) = payload.id_status_mahasiswa {
            active_model.id_status_mahasiswa = Set(Some(id_status_mahasiswa));
        }
    if let Some(nama_status_mahasiswa) = payload.nama_status_mahasiswa {
            active_model.nama_status_mahasiswa = Set(Some(nama_status_mahasiswa));
        }
    if let Some(ips) = payload.ips {
            active_model.ips = Set(Some(ips));
        }
    if let Some(ipk) = payload.ipk {
            active_model.ipk = Set(Some(ipk));
        }
    if let Some(sks_semester) = payload.sks_semester {
            active_model.sks_semester = Set(Some(sks_semester));
        }
    if let Some(sks_total) = payload.sks_total {
            active_model.sks_total = Set(Some(sks_total));
        }
    if let Some(biaya_kuliah_smt) = payload.biaya_kuliah_smt {
            active_model.biaya_kuliah_smt = Set(Some(biaya_kuliah_smt));
        }
    if let Some(id_pembiayaan) = payload.id_pembiayaan {
            active_model.id_pembiayaan = Set(Some(id_pembiayaan));
        }
    if let Some(status_sync) = payload.status_sync {
            active_model.status_sync = Set(Some(status_sync));
        }
    active_model.updated_at = Set(Some(now));
    active_model.updated_by = Set(auth_user_id(depot));

        let item = active_model.update(db).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        Ok(Json(PerkuliahanMahasiswaResponse {
            id: item.id,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,
            id_registrasi_mahasiswa: item.id_registrasi_mahasiswa,
            nim: item.nim,
            nama_mahasiswa: item.nama_mahasiswa,
            angkatan: item.angkatan,
            id_prodi: item.id_prodi,
            nama_program_studi: item.nama_program_studi,
            id_periode_masuk: item.id_periode_masuk,
            id_semester: item.id_semester,
            nama_semester: item.nama_semester,
            id_status_mahasiswa: item.id_status_mahasiswa,
            nama_status_mahasiswa: item.nama_status_mahasiswa,
            ips: item.ips,
            ipk: item.ipk,
            sks_semester: item.sks_semester,
            sks_total: item.sks_total,
            biaya_kuliah_smt: item.biaya_kuliah_smt,
            id_pembiayaan: item.id_pembiayaan,
            status_sync: item.status_sync,

        }))
}
#[endpoint(tags("Feeder - Master - PerkuliahanMahasiswa"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn delete(
        req: &mut Request,
        depot: &mut Depot,
) -> Result<Json<MessageResponse>, StatusError> {
        let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
            StatusError::internal_server_error().brief("Database connection missing")
        })?;

        let id_str = req.param::<String>("id").ok_or_else(|| StatusError::bad_request().brief("Missing parameter id"))?;
        let id = Uuid::parse_str(&id_str).map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

        let existing = entity_mod::Entity::find_by_id(id)
            .filter(entity_mod::Column::DeletedAt.is_null())
            .one(db)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
            .ok_or_else(|| StatusError::not_found().brief("PerkuliahanMahasiswa not found"))?;

        let now = Utc::now().naive_utc();
        let mut active_model = existing.into_active_model();

        active_model.deleted_at = Set(Some(now));
        active_model.updated_at = Set(Some(now));
        active_model.updated_by = Set(auth_user_id(depot));

        active_model.update(db).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        Ok(Json(MessageResponse {
            message: "PerkuliahanMahasiswa deleted successfully".to_string(),
        }))
}
