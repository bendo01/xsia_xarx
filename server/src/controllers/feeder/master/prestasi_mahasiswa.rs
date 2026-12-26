use chrono::Utc;
use salvo::prelude::*;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, IntoActiveModel,
    PaginatorTrait, QueryFilter, QueryOrder, Set,
};
use uuid::Uuid;
use validator::Validate;

use crate::dtos::feeder::master::prestasi_mahasiswa::{
    CreatePrestasiMahasiswaRequest, PrestasiMahasiswaQuery, PrestasiMahasiswaResponse, PaginatedPrestasiMahasiswaResponse,
    UpdatePrestasiMahasiswaRequest,
};
use crate::dtos::common::reference::MessageResponse;
use crate::models::feeder::master::prestasi_mahasiswa as entity_mod;
use crate::middleware::auth::auth_user_id;

#[endpoint(tags("Feeder - Master - PrestasiMahasiswa"), status_codes(200, 500))]
pub async fn index(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<PaginatedPrestasiMahasiswaResponse>, StatusError> {
    let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
        StatusError::internal_server_error().brief("Database connection missing")
    })?;

    let query: PrestasiMahasiswaQuery = req.parse_queries().unwrap_or_default();
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(10);

    let select = entity_mod::Entity::find().filter(entity_mod::Column::DeletedAt.is_null());

    let paginator = select
        .order_by_asc(entity_mod::Column::Id)
        .paginate(db, page_size);

    let total = paginator.num_items().await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;
    let total_pages = (total as f64 / page_size as f64).ceil() as u64;

    let items = paginator.fetch_page(page.saturating_sub(1)).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

    let data = items.into_iter().map(|item| PrestasiMahasiswaResponse {
            id: item.id,
            id_prestasi: item.id_prestasi,
            id_mahasiswa: item.id_mahasiswa,
            nama_mahasiswa: item.nama_mahasiswa,
            id_jenis_prestasi: item.id_jenis_prestasi,
            nama_jenis_prestasi: item.nama_jenis_prestasi,
            id_tingkat_prestasi: item.id_tingkat_prestasi,
            nama_tingkat_prestasi: item.nama_tingkat_prestasi,
            nama_prestasi: item.nama_prestasi,
            tahun_prestasi: item.tahun_prestasi,
            penyelenggara: item.penyelenggara,
            peringkat: item.peringkat,
            id_aktivitas: item.id_aktivitas,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,

    }).collect();

    Ok(Json(PaginatedPrestasiMahasiswaResponse {
        data,
        total,
        page,
        page_size,
        total_pages,
    }))
}

#[endpoint(tags("Feeder - Master - PrestasiMahasiswa"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn show(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<PrestasiMahasiswaResponse>, StatusError> {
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
        .ok_or_else(|| StatusError::not_found().brief("PrestasiMahasiswa not found"))?;

    Ok(Json(PrestasiMahasiswaResponse {
            id: item.id,
            id_prestasi: item.id_prestasi,
            id_mahasiswa: item.id_mahasiswa,
            nama_mahasiswa: item.nama_mahasiswa,
            id_jenis_prestasi: item.id_jenis_prestasi,
            nama_jenis_prestasi: item.nama_jenis_prestasi,
            id_tingkat_prestasi: item.id_tingkat_prestasi,
            nama_tingkat_prestasi: item.nama_tingkat_prestasi,
            nama_prestasi: item.nama_prestasi,
            tahun_prestasi: item.tahun_prestasi,
            penyelenggara: item.penyelenggara,
            peringkat: item.peringkat,
            id_aktivitas: item.id_aktivitas,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,

    }))
}#[endpoint(tags("Feeder - Master - PrestasiMahasiswa"), status_codes(200, 400, 500))]
pub async fn store(
        req: &mut Request,
        depot: &mut Depot,
) -> Result<Json<PrestasiMahasiswaResponse>, StatusError> {
        let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
            StatusError::internal_server_error().brief("Database connection missing")
        })?;

        let payload: CreatePrestasiMahasiswaRequest = req.parse_json().await.map_err(|e| {
            StatusError::bad_request().brief(format!("Invalid JSON payload: {}", e))
        })?;

        payload.validate().map_err(|e| StatusError::bad_request().brief(e.to_string()))?;

        let now = Utc::now().naive_utc();
        let new_id = Uuid::new_v4();

        let active_model = entity_mod::ActiveModel {
            id: Set(new_id),
        id_prestasi: Set(payload.id_prestasi),
        id_mahasiswa: Set(payload.id_mahasiswa),
        nama_mahasiswa: Set(payload.nama_mahasiswa),
        id_jenis_prestasi: Set(payload.id_jenis_prestasi),
        nama_jenis_prestasi: Set(payload.nama_jenis_prestasi),
        id_tingkat_prestasi: Set(payload.id_tingkat_prestasi),
        nama_tingkat_prestasi: Set(payload.nama_tingkat_prestasi),
        nama_prestasi: Set(payload.nama_prestasi),
        tahun_prestasi: Set(payload.tahun_prestasi),
        penyelenggara: Set(payload.penyelenggara),
        peringkat: Set(payload.peringkat),
        id_aktivitas: Set(payload.id_aktivitas),
        created_at: Set(Some(now)),
        updated_at: Set(Some(now)),
        deleted_at: Set(None),
        sync_at: Set(None),
        created_by: Set(auth_user_id(depot)),
        updated_by: Set(auth_user_id(depot)),
    };

        let item = active_model.insert(db).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        Ok(Json(PrestasiMahasiswaResponse {
            id: item.id,
            id_prestasi: item.id_prestasi,
            id_mahasiswa: item.id_mahasiswa,
            nama_mahasiswa: item.nama_mahasiswa,
            id_jenis_prestasi: item.id_jenis_prestasi,
            nama_jenis_prestasi: item.nama_jenis_prestasi,
            id_tingkat_prestasi: item.id_tingkat_prestasi,
            nama_tingkat_prestasi: item.nama_tingkat_prestasi,
            nama_prestasi: item.nama_prestasi,
            tahun_prestasi: item.tahun_prestasi,
            penyelenggara: item.penyelenggara,
            peringkat: item.peringkat,
            id_aktivitas: item.id_aktivitas,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,

        }))
}

#[endpoint(tags("Feeder - Master - PrestasiMahasiswa"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn update(
        req: &mut Request,
        depot: &mut Depot,
) -> Result<Json<PrestasiMahasiswaResponse>, StatusError> {
        let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
            StatusError::internal_server_error().brief("Database connection missing")
        })?;

        let id_str = req.param::<String>("id").ok_or_else(|| StatusError::bad_request().brief("Missing parameter id"))?;
        let id = Uuid::parse_str(&id_str).map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

        let payload: UpdatePrestasiMahasiswaRequest = req.parse_json().await.map_err(|e| {
            StatusError::bad_request().brief(format!("Invalid JSON payload: {}", e))
        })?;

        payload.validate().map_err(|e| StatusError::bad_request().brief(e.to_string()))?;

        let existing = entity_mod::Entity::find_by_id(id)
            .filter(entity_mod::Column::DeletedAt.is_null())
            .one(db)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
            .ok_or_else(|| StatusError::not_found().brief("PrestasiMahasiswa not found"))?;

        let now = Utc::now().naive_utc();
        let mut active_model = existing.into_active_model();

    if let Some(id_prestasi) = payload.id_prestasi {
            active_model.id_prestasi = Set(Some(id_prestasi));
        }
    if let Some(id_mahasiswa) = payload.id_mahasiswa {
            active_model.id_mahasiswa = Set(Some(id_mahasiswa));
        }
    if let Some(nama_mahasiswa) = payload.nama_mahasiswa {
            active_model.nama_mahasiswa = Set(Some(nama_mahasiswa));
        }
    if let Some(id_jenis_prestasi) = payload.id_jenis_prestasi {
            active_model.id_jenis_prestasi = Set(Some(id_jenis_prestasi));
        }
    if let Some(nama_jenis_prestasi) = payload.nama_jenis_prestasi {
            active_model.nama_jenis_prestasi = Set(Some(nama_jenis_prestasi));
        }
    if let Some(id_tingkat_prestasi) = payload.id_tingkat_prestasi {
            active_model.id_tingkat_prestasi = Set(Some(id_tingkat_prestasi));
        }
    if let Some(nama_tingkat_prestasi) = payload.nama_tingkat_prestasi {
            active_model.nama_tingkat_prestasi = Set(Some(nama_tingkat_prestasi));
        }
    if let Some(nama_prestasi) = payload.nama_prestasi {
            active_model.nama_prestasi = Set(Some(nama_prestasi));
        }
    if let Some(tahun_prestasi) = payload.tahun_prestasi {
            active_model.tahun_prestasi = Set(Some(tahun_prestasi));
        }
    if let Some(penyelenggara) = payload.penyelenggara {
            active_model.penyelenggara = Set(Some(penyelenggara));
        }
    if let Some(peringkat) = payload.peringkat {
            active_model.peringkat = Set(Some(peringkat));
        }
    if let Some(id_aktivitas) = payload.id_aktivitas {
            active_model.id_aktivitas = Set(Some(id_aktivitas));
        }
    active_model.updated_at = Set(Some(now));
    active_model.updated_by = Set(auth_user_id(depot));

        let item = active_model.update(db).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        Ok(Json(PrestasiMahasiswaResponse {
            id: item.id,
            id_prestasi: item.id_prestasi,
            id_mahasiswa: item.id_mahasiswa,
            nama_mahasiswa: item.nama_mahasiswa,
            id_jenis_prestasi: item.id_jenis_prestasi,
            nama_jenis_prestasi: item.nama_jenis_prestasi,
            id_tingkat_prestasi: item.id_tingkat_prestasi,
            nama_tingkat_prestasi: item.nama_tingkat_prestasi,
            nama_prestasi: item.nama_prestasi,
            tahun_prestasi: item.tahun_prestasi,
            penyelenggara: item.penyelenggara,
            peringkat: item.peringkat,
            id_aktivitas: item.id_aktivitas,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,

        }))
}
#[endpoint(tags("Feeder - Master - PrestasiMahasiswa"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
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
            .ok_or_else(|| StatusError::not_found().brief("PrestasiMahasiswa not found"))?;

        let now = Utc::now().naive_utc();
        let mut active_model = existing.into_active_model();

        active_model.deleted_at = Set(Some(now));
        active_model.updated_at = Set(Some(now));
        active_model.updated_by = Set(auth_user_id(depot));

        active_model.update(db).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        Ok(Json(MessageResponse {
            message: "PrestasiMahasiswa deleted successfully".to_string(),
        }))
}
