use axum::{
    body::Body,
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::Response,
    Json,
};
use sqlx::{QueryBuilder, Sqlite, SqlitePool};
use tokio_util::io::ReaderStream;

use crate::models::{FileQuery, PaperDetailDto, PaperQuery, PaperSummaryDto, UniversityDto};

pub async fn list_universities(
    State(pool): State<SqlitePool>,
) -> Result<Json<Vec<UniversityDto>>, (StatusCode, String)> {
    let rows = sqlx::query_as::<_, UniversityDto>(
        "SELECT id, slug, name, city, state FROM universities ORDER BY name ASC",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(rows))
}

pub async fn list_papers(
    State(pool): State<SqlitePool>,
    Query(params): Query<PaperQuery>,
) -> Result<Json<Vec<PaperSummaryDto>>, (StatusCode, String)> {
    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT
            p.id,
            s.code AS code,
            s.name AS subject,
            p.year,
            p.session,
            p.exam_type,
            b.code AS branch_code,
            sem.number AS semester_num,
            sem.label AS semester_label,
            u.slug AS university_slug,
            UPPER(u.slug) AS university_badge,
            p.pdf_url,
            p.marks
         FROM papers p
         JOIN subjects s ON p.subject_id = s.id
         JOIN semesters sem ON s.semester_id = sem.id
         JOIN branches b ON sem.branch_id = b.id
         JOIN courses c ON b.course_id = c.id
         JOIN universities u ON c.university_id = u.id
         WHERE 1 = 1",
    );

    if let Some(univ) = params.univ.as_deref().filter(|v| !v.is_empty()) {
        qb.push(" AND LOWER(u.slug) = LOWER(");
        qb.push_bind(univ);
        qb.push(")");
    }

    if let Some(branch) = params.branch.as_deref().filter(|v| !v.is_empty()) {
        qb.push(" AND LOWER(b.code) = LOWER(");
        qb.push_bind(branch);
        qb.push(")");
    }

    if let Some(sem) = params.sem {
        qb.push(" AND sem.number = ");
        qb.push_bind(sem);
    }

    if let Some(q) = params.q.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        let pattern = format!("%{}%", q.to_lowercase());
        qb.push(" AND (LOWER(s.code) LIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" OR LOWER(s.name) LIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" OR CAST(p.year AS TEXT) LIKE ");
        qb.push_bind(pattern);
        qb.push(")");
    }

    qb.push(" ORDER BY p.year DESC, s.code ASC");

    let rows = qb
        .build_query_as::<PaperSummaryDto>()
        .fetch_all(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(rows))
}

pub async fn get_paper_by_id(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<PaperDetailDto>, (StatusCode, String)> {
    let row = sqlx::query_as::<_, PaperDetailDto>(
        "SELECT
            p.id,
            s.code AS code,
            s.name AS subject,
            p.year,
            p.session,
            p.exam_type,
            b.code AS branch_code,
            b.name AS branch_name,
            sem.number AS semester_num,
            sem.label AS semester_label,
            u.name AS university_name,
            p.pdf_url,
            p.marks
         FROM papers p
         JOIN subjects s ON p.subject_id = s.id
         JOIN semesters sem ON s.semester_id = sem.id
         JOIN branches b ON sem.branch_id = b.id
         JOIN courses c ON b.course_id = c.id
         JOIN universities u ON c.university_id = u.id
         WHERE p.id = ?",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    match row {
        Some(paper) => Ok(Json(paper)),
        None => Err((StatusCode::NOT_FOUND, format!("Paper {id} not found"))),
    }
}

pub async fn serve_paper_pdf(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    Query(params): Query<FileQuery>,
) -> Result<Response, (StatusCode, String)> {
    let paper = sqlx::query_as::<_, PaperDetailDto>(
        "SELECT
            p.id,
            s.code AS code,
            s.name AS subject,
            p.year,
            p.session,
            p.exam_type,
            b.code AS branch_code,
            b.name AS branch_name,
            sem.number AS semester_num,
            sem.label AS semester_label,
            u.name AS university_name,
            p.pdf_url,
            p.marks
         FROM papers p
         JOIN subjects s ON p.subject_id = s.id
         JOIN semesters sem ON s.semester_id = sem.id
         JOIN branches b ON sem.branch_id = b.id
         JOIN courses c ON b.course_id = c.id
         JOIN universities u ON c.university_id = u.id
         WHERE p.id = ?",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .ok_or_else(|| (StatusCode::NOT_FOUND, format!("Paper {id} not found")))?;

    let uploads_dir = std::env::var("UPLOADS_DIR").unwrap_or_else(|_| "uploads".to_string());
    let local_path = if let Some(fname) = paper.pdf_url.strip_prefix("/uploads/") {
        std::path::PathBuf::from(&uploads_dir).join(fname)
    } else {
        std::path::PathBuf::from(paper.pdf_url.trim_start_matches('/'))
    };

    let file = tokio::fs::File::open(&local_path)
        .await
        .map_err(|_| (StatusCode::NOT_FOUND, "Uploaded PDF file not found on disk".to_string()))?;

    let filename = format!("{}_{}.pdf", paper.code, paper.year);
    let disposition = if params.download.unwrap_or(false) {
        format!("attachment; filename=\"{filename}\"")
    } else {
        format!("inline; filename=\"{filename}\"")
    };

    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/pdf"));
    if let Ok(val) = HeaderValue::from_str(&disposition) {
        headers.insert(header::CONTENT_DISPOSITION, val);
    }

    let stream = ReaderStream::new(file);
    let body = Body::from_stream(stream);
    Response::builder()
        .status(StatusCode::OK)
        .body(body)
        .map(|mut resp| {
            *resp.headers_mut() = headers;
            resp
        })
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}
