use salvo::prelude::*;

use crate::middleware::rbac::NamedRouterExt;

pub mod administrator;
pub mod common;
pub mod institution;
pub mod lecturer;
pub mod student;
pub mod unit;

/// Dedicated optimized chart endpoints mounted under `/api/v1/charts`.
pub fn router() -> Router {
    Router::with_path("charts")
        .push(
            Router::with_path("administrator")
                .get_named("charts.administrator", administrator::overview),
        )
        .push(
            Router::with_path("institution/{institution_id}")
                .get_named("charts.institution", institution::overview),
        )
        .push(
            Router::with_path("unit/{unit_id}")
                .get_named("charts.unit", unit::overview),
        )
        .push(
            Router::with_path("lecturer/{lecturer_id}")
                .get_named("charts.lecturer", lecturer::overview),
        )
        .push(
            Router::with_path("student/{student_id}")
                .get_named("charts.student", student::overview),
        )
}
