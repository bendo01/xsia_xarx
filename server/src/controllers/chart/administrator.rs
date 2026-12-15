use std::collections::HashMap;

use chrono::{NaiveDate, Utc};
use salvo::prelude::*;
use sea_orm::{
    ColumnTrait, Condition, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
    QueryOrder, QuerySelect,
};
use uuid::Uuid;

use crate::controllers::chart::common::{
    compute_raw_age_years, internal, load_person_reference_maps, round1, sort_slices,
};
use crate::dtos::chart::{
    AdministratorChartResponse, AdministratorCountsChart, AdministratorFeederParityRow,
    AdministratorInstitutionOption, AdministratorKnowledgeSummary, AdministratorSystemChart,
    AdministratorUnitBreakdown, ChartSlice,
};
use crate::dtos::person::master::individual::{
    IndividualStatisticDistribution, IndividualStatisticItem, IndividualStatisticsResponse,
};
use crate::jobs::embedding::embed::pdf_queue_length;
use crate::models::academic::campaign::transaction::teaches;
use crate::models::academic::candidate::master::candidates;
use crate::models::academic::course::master::{courses, curriculums};
use crate::models::academic::lecturer::master::lecturers;
use crate::models::academic::student::campaign::{detail_activities, student_activities};
use crate::models::academic::student::final_assignment::transaction::submissions;
use crate::models::academic::student::master::students;
use crate::models::academic::survey::transaction::conducts;
use crate::models::ai::chunk;
use crate::models::auth::{permission, role, user};
use crate::models::building::master::{buildings, rooms};
use crate::models::document::transaction::archives::{self, CHUNKABLE_TYPE};
use crate::models::feeder::akumulasi::jumlah_data;
use crate::models::institution::master::{employees, institutions, staffes, units};
use crate::models::institution::reference::unit_types;
use crate::models::person::master::individual;
use crate::services::ai::docling;
use crate::services::auth::data_scope::DataScope;

async fn group_individual_by<C: ColumnTrait>(
    db: &DatabaseConnection,
    col: C,
    names: &HashMap<Uuid, String>,
) -> Result<Vec<IndividualStatisticItem>, StatusError> {
    let rows = individual::Entity::find()
        .filter(individual::Column::DeletedAt.is_null())
        .select_only()
        .column(col)
        .column_as(individual::Column::Id.count(), "cnt")
        .group_by(col)
        .into_tuple::<(Option<Uuid>, i64)>()
        .all(db)
        .await
        .map_err(internal)?;

    let mut acc: HashMap<String, i64> = HashMap::new();
    for (ref_id, cnt) in rows {
        let label = ref_id
            .and_then(|id| names.get(&id).cloned())
            .unwrap_or_else(|| "Tidak Diketahui".to_string());
        *acc.entry(label).or_insert(0) += cnt;
    }
    let mut items: Vec<IndividualStatisticItem> = acc
        .into_iter()
        .map(|(name, count)| IndividualStatisticItem { name, count })
        .collect();
    items.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.name.cmp(&b.name)));
    Ok(items)
}

async fn fetch_counts(db: &DatabaseConnection) -> Result<AdministratorCountsChart, StatusError> {
    let (g1, g2, g3) = tokio::try_join!(
        async {
            tokio::try_join!(
                user::Entity::find().filter(user::Column::DeletedAt.is_null()).count(db),
                role::Entity::find().filter(role::Column::DeletedAt.is_null()).count(db),
                permission::Entity::find().filter(permission::Column::DeletedAt.is_null()).count(db),
                individual::Entity::find().filter(individual::Column::DeletedAt.is_null()).count(db),
                institutions::Entity::find().filter(institutions::Column::DeletedAt.is_null()).count(db),
                units::Entity::find().filter(units::Column::DeletedAt.is_null()).count(db),
                employees::Entity::find().filter(employees::Column::DeletedAt.is_null()).count(db),
            )
            .map_err(internal)
        },
        async {
            tokio::try_join!(
                staffes::Entity::find().filter(staffes::Column::DeletedAt.is_null()).count(db),
                students::Entity::find().filter(students::Column::DeletedAt.is_null()).count(db),
                lecturers::Entity::find().filter(lecturers::Column::DeletedAt.is_null()).count(db),
                candidates::Entity::find().filter(candidates::Column::DeletedAt.is_null()).count(db),
                courses::Entity::find().filter(courses::Column::DeletedAt.is_null()).count(db),
                curriculums::Entity::find().filter(curriculums::Column::DeletedAt.is_null()).count(db),
                teaches::Entity::find().filter(teaches::Column::DeletedAt.is_null()).count(db),
            )
            .map_err(internal)
        },
        async {
            tokio::try_join!(
                student_activities::Entity::find().filter(student_activities::Column::DeletedAt.is_null()).count(db),
                detail_activities::Entity::find().filter(detail_activities::Column::DeletedAt.is_null()).count(db),
                submissions::Entity::find().filter(submissions::Column::DeletedAt.is_null()).count(db),
                conducts::Entity::find().filter(conducts::Column::DeletedAt.is_null()).count(db),
                archives::Entity::find().filter(archives::Column::DeletedAt.is_null()).count(db),
                buildings::Entity::find().filter(buildings::Column::DeletedAt.is_null()).count(db),
                rooms::Entity::find().filter(rooms::Column::DeletedAt.is_null()).count(db),
            )
            .map_err(internal)
        },
    )?;

    Ok(AdministratorCountsChart {
        users: g1.0 as i64,
        roles: g1.1 as i64,
        permissions: g1.2 as i64,
        individuals: g1.3 as i64,
        institutions: g1.4 as i64,
        units: g1.5 as i64,
        employees: g1.6 as i64,
        staff: g2.0 as i64,
        students: g2.1 as i64,
        lecturers: g2.2 as i64,
        candidates: g2.3 as i64,
        courses: g2.4 as i64,
        curriculums: g2.5 as i64,
        teaches: g2.6 as i64,
        student_activities: g3.0 as i64,
        detail_activities: g3.1 as i64,
        submissions: g3.2 as i64,
        survey_conducts: g3.3 as i64,
        archives: g3.4 as i64,
        buildings: g3.5 as i64,
        rooms: g3.6 as i64,
    })
}

async fn fetch_system_chart(db: &DatabaseConnection) -> Result<AdministratorSystemChart, StatusError> {
    let inst_fut = institutions::Entity::find()
        .filter(institutions::Column::DeletedAt.is_null())
        .order_by_asc(institutions::Column::Name)
        .select_only()
        .column(institutions::Column::Id)
        .column(institutions::Column::Name)
        .column(institutions::Column::Code)
        .column(institutions::Column::IsActive)
        .into_tuple::<(Uuid, Option<String>, Option<String>, bool)>()
        .all(db);

    let unit_groups_fut = units::Entity::find()
        .filter(units::Column::DeletedAt.is_null())
        .select_only()
        .column(units::Column::UnitTypeId)
        .column(units::Column::IsActive)
        .column_as(units::Column::Id.count(), "cnt")
        .group_by(units::Column::UnitTypeId)
        .group_by(units::Column::IsActive)
        .into_tuple::<(Uuid, bool, i64)>()
        .all(db);

    let unit_types_fut = unit_types::Entity::find()
        .filter(unit_types::Column::DeletedAt.is_null())
        .select_only()
        .column(unit_types::Column::Id)
        .column(unit_types::Column::Name)
        .into_tuple::<(Uuid, String)>()
        .all(db);

    let feeder_fut = jumlah_data::Entity::find()
        .filter(jumlah_data::Column::DeletedAt.is_null())
        .select_only()
        .column(jumlah_data::Column::Name)
        .column(jumlah_data::Column::TotalApp)
        .column(jumlah_data::Column::TotalFeeder)
        .into_tuple::<(String, Option<i32>, Option<i32>)>()
        .all(db);

    let archives_fut = archives::Entity::find()
        .filter(archives::Column::DeletedAt.is_null())
        .filter(archives::Column::IsKnowledge.eq(true))
        .select_only()
        .column(archives::Column::Id)
        .column(archives::Column::Name)
        .into_tuple::<(Uuid, String)>()
        .all(db);

    let chunks_fut = chunk::Entity::find()
        .filter(chunk::Column::DeletedAt.is_null())
        .filter(chunk::Column::ChunkableType.eq(CHUNKABLE_TYPE))
        .select_only()
        .column(chunk::Column::ChunkableId)
        .column_as(chunk::Column::Id.count(), "cnt")
        .group_by(chunk::Column::ChunkableId)
        .into_tuple::<(Uuid, i64)>()
        .all(db);

    let (inst_rows, unit_group_rows, unit_type_rows, feeder_rows, archive_rows, chunk_rows) =
        tokio::try_join!(
            inst_fut,
            unit_groups_fut,
            unit_types_fut,
            feeder_fut,
            archives_fut,
            chunks_fut
        )
        .map_err(internal)?;

    let (queue_length, docling_available) =
        tokio::join!(pdf_queue_length(db), docling::is_available());

    let mut inst_list: Vec<AdministratorInstitutionOption> = inst_rows
        .into_iter()
        .map(|(id, name, code, active)| {
            let code_str = code.unwrap_or_default();
            let display = name
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| if !code_str.is_empty() { code_str.clone() } else { id.to_string() });
            AdministratorInstitutionOption {
                id,
                name: display,
                code: code_str,
                active,
            }
        })
        .collect();
    inst_list.sort_by(|a, b| a.name.cmp(&b.name));

    let type_names: HashMap<Uuid, String> = unit_type_rows.into_iter().collect();
    let mut by_type_map: HashMap<String, i64> = HashMap::new();
    let mut active_units = 0i64;
    let mut inactive_units = 0i64;
    for (type_id, is_active, cnt) in unit_group_rows {
        if is_active {
            active_units += cnt;
        } else {
            inactive_units += cnt;
        }
        let name = type_names
            .get(&type_id)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Unknown".to_string());
        *by_type_map.entry(name).or_insert(0) += cnt;
    }
    let total_units = active_units + inactive_units;
    let units_by_type = sort_slices(
        by_type_map
            .into_iter()
            .filter(|(_, v)| *v > 0)
            .map(|(name, v)| ChartSlice {
                name,
                value: v as f64,
            })
            .collect(),
    );

    let mut feeder_parity: Vec<AdministratorFeederParityRow> = feeder_rows
        .into_iter()
        .filter_map(|(name, app_opt, feeder_opt)| {
            let name = name.trim().to_string();
            let app = app_opt.unwrap_or(0).max(0) as i64;
            let feeder = feeder_opt.unwrap_or(0).max(0) as i64;
            if name.is_empty() || (app == 0 && feeder == 0) {
                return None;
            }
            let coverage_pct = (feeder > 0).then(|| round1((app as f64 / feeder as f64) * 100.0));
            Some(AdministratorFeederParityRow {
                name,
                app,
                feeder,
                diff: app - feeder,
                coverage_pct,
            })
        })
        .collect();
    feeder_parity.sort_by(|a, b| {
        b.app
            .max(b.feeder)
            .cmp(&a.app.max(a.feeder))
            .then_with(|| a.name.cmp(&b.name))
    });

    let chunk_map: HashMap<Uuid, i64> = chunk_rows.into_iter().collect();
    let mut knowledge_items = Vec::new();
    let mut total_chunks = 0i64;
    let mut indexed_docs = 0i64;
    let mut unindexed_docs = 0i64;
    for (aid, name) in archive_rows {
        let cnt = chunk_map.get(&aid).copied().unwrap_or(0);
        total_chunks += cnt;
        if cnt > 0 {
            indexed_docs += 1;
            let trimmed = name.trim();
            if !trimmed.is_empty() {
                knowledge_items.push(ChartSlice {
                    name: trimmed.to_string(),
                    value: cnt as f64,
                });
            }
        } else {
            unindexed_docs += 1;
        }
    }

    Ok(AdministratorSystemChart {
        institutions: inst_list,
        units: AdministratorUnitBreakdown {
            by_type: units_by_type,
            active: active_units,
            inactive: inactive_units,
        },
        total_units,
        feeder_parity,
        knowledge: AdministratorKnowledgeSummary {
            items: sort_slices(knowledge_items),
            total_chunks,
            indexed_docs,
            unindexed_docs,
            queue_length,
            docling_available,
        },
    })
}

async fn fetch_person_statistics(
    db: &DatabaseConnection,
) -> Result<IndividualStatisticsResponse, StatusError> {
    let refs = load_person_reference_maps(db).await?;

    let (flags, dists_a, dists_b, birth_dates) = tokio::try_join!(
        async {
            tokio::try_join!(
                individual::Entity::find()
                    .filter(individual::Column::DeletedAt.is_null())
                    .count(db),
                individual::Entity::find()
                    .filter(individual::Column::DeletedAt.is_null())
                    .filter(individual::Column::IsDeceased.eq(true))
                    .count(db),
                individual::Entity::find()
                    .filter(individual::Column::DeletedAt.is_null())
                    .filter(individual::Column::IsSpecialNeed.eq(true))
                    .count(db),
                individual::Entity::find()
                    .filter(individual::Column::DeletedAt.is_null())
                    .filter(individual::Column::IsSocialProtectionCardRecipient.eq(true))
                    .count(db),
            )
            .map_err(internal)
        },
        async {
            tokio::try_join!(
                group_individual_by(db, individual::Column::GenderId, &refs.genders),
                group_individual_by(db, individual::Column::MaritalStatusId, &refs.marital_statuses),
                group_individual_by(db, individual::Column::ReligionId, &refs.religions),
                group_individual_by(db, individual::Column::EducationId, &refs.educations),
                group_individual_by(db, individual::Column::OccupationId, &refs.occupations),
            )
        },
        async {
            tokio::try_join!(
                group_individual_by(db, individual::Column::ProfessionId, &refs.professions),
                group_individual_by(db, individual::Column::IncomeId, &refs.incomes),
                group_individual_by(
                    db,
                    individual::Column::IdentificationTypeId,
                    &refs.identification_types
                ),
                group_individual_by(
                    db,
                    individual::Column::AgeClassificationId,
                    &refs.age_classifications
                ),
            )
        },
        async {
            individual::Entity::find()
                .filter(individual::Column::DeletedAt.is_null())
                .filter(
                    Condition::any()
                        .add(individual::Column::IsDeceased.eq(false))
                        .add(individual::Column::IsDeceased.is_null()),
                )
                .select_only()
                .column(individual::Column::BirthDate)
                .into_tuple::<NaiveDate>()
                .all(db)
                .await
                .map_err(internal)
        },
    )?;

    let today = Utc::now().date_naive();
    let mut bucket_counts = [0i64; 7];
    for bd in birth_dates {
        let age = compute_raw_age_years(bd, today);
        let idx = match age {
            ..17 => 0,
            17..25 => 1,
            25..35 => 2,
            35..45 => 3,
            45..55 => 4,
            55..65 => 5,
            _ => 6,
        };
        bucket_counts[idx] += 1;
    }
    const LABELS: [&str; 7] = ["< 17", "17-24", "25-34", "35-44", "45-54", "55-64", "65+"];
    let age_groups = LABELS
        .into_iter()
        .zip(bucket_counts)
        .filter(|(_, count)| *count > 0)
        .map(|(name, count)| IndividualStatisticItem {
            name: name.to_string(),
            count,
        })
        .collect();

    let distributions = vec![
        IndividualStatisticDistribution { key: "gender".into(), label: "Jenis Kelamin".into(), items: dists_a.0 },
        IndividualStatisticDistribution { key: "marital_status".into(), label: "Status Pernikahan".into(), items: dists_a.1 },
        IndividualStatisticDistribution { key: "religion".into(), label: "Agama".into(), items: dists_a.2 },
        IndividualStatisticDistribution { key: "education".into(), label: "Pendidikan".into(), items: dists_a.3 },
        IndividualStatisticDistribution { key: "occupation".into(), label: "Pekerjaan".into(), items: dists_a.4 },
        IndividualStatisticDistribution { key: "profession".into(), label: "Profesi".into(), items: dists_b.0 },
        IndividualStatisticDistribution { key: "income".into(), label: "Penghasilan".into(), items: dists_b.1 },
        IndividualStatisticDistribution { key: "identification_type".into(), label: "Jenis Identitas".into(), items: dists_b.2 },
        IndividualStatisticDistribution { key: "age_classification".into(), label: "Klasifikasi Usia".into(), items: dists_b.3 },
    ];

    Ok(IndividualStatisticsResponse {
        total: flags.0 as i64,
        deceased: flags.1 as i64,
        special_need: flags.2 as i64,
        social_protection_card_recipient: flags.3 as i64,
        distributions,
        age_groups,
    })
}

/// Optimized all-in-one administrator chart endpoint using pure SeaORM queries executed in parallel.
#[endpoint(tags("Charts"), status_codes(200, 403, 500))]
pub async fn overview(depot: &mut Depot) -> Result<Json<AdministratorChartResponse>, StatusError> {
    let db = depot
        .get_typed::<DatabaseConnection>()
        .map_err(|_| StatusError::internal_server_error().brief("Database connection missing"))?;

    let scope = DataScope::resolve(db, depot).await?;
    if !matches!(scope, DataScope::All) {
        return Err(StatusError::forbidden().brief("Administrator access required"));
    }

    let (counts, system, person_statistics) = tokio::try_join!(
        fetch_counts(db),
        fetch_system_chart(db),
        fetch_person_statistics(db),
    )?;

    Ok(Json(AdministratorChartResponse {
        counts,
        system,
        person_statistics,
    }))
}
