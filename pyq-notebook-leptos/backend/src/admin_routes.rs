use axum::{
    extract::{Multipart, Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::path::PathBuf;
use tokio::io::AsyncWriteExt;

use crate::auth::AdminClaims;

const MAX_PDF_BYTES: usize = 25 * 1024 * 1024; // 25 MB

#[derive(Debug, Deserialize)]
pub struct CreateHierarchyRequest {
    pub university_slug: String,
    pub university_name: String,
    pub city: String,
    pub state: String,
    pub course_slug: String,
    pub course_name: String,
    pub branch_code: String,
    pub branch_name: String,
    pub semester_num: i64,
    pub subject_code: String,
    pub subject_name: String,
}

#[derive(Debug, Serialize)]
pub struct HierarchyResponse {
    pub subject_id: i64,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePaperRequest {
    pub year: Option<i64>,
    pub session: Option<String>,
    pub exam_type: Option<String>,
    pub marks: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct UploadPaperResponse {
    pub id: i64,
    pub pdf_url: String,
    pub message: String,
}

fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

pub async fn create_hierarchy(
    _admin: AdminClaims,
    State(pool): State<SqlitePool>,
    Json(req): Json<CreateHierarchyRequest>,
) -> Result<Json<HierarchyResponse>, (StatusCode, String)> {
    let univ_id: i64 = sqlx::query_scalar(
        "INSERT INTO universities (slug, name, city, state) VALUES (?, ?, ?, ?)
         ON CONFLICT(slug) DO UPDATE SET name = excluded.name
         RETURNING id",
    )
    .bind(req.university_slug.trim().to_lowercase())
    .bind(req.university_name.trim())
    .bind(req.city.trim())
    .bind(req.state.trim())
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let course_id: i64 = sqlx::query_scalar(
        "INSERT INTO courses (university_id, slug, name, duration_years) VALUES (?, ?, ?, 4)
         ON CONFLICT(university_id, slug) DO UPDATE SET name = excluded.name
         RETURNING id",
    )
    .bind(univ_id)
    .bind(req.course_slug.trim().to_lowercase())
    .bind(req.course_name.trim())
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let branch_id: i64 = sqlx::query_scalar(
        "INSERT INTO branches (course_id, code, name) VALUES (?, ?, ?)
         ON CONFLICT(course_id, code) DO UPDATE SET name = excluded.name
         RETURNING id",
    )
    .bind(course_id)
    .bind(req.branch_code.trim().to_uppercase())
    .bind(req.branch_name.trim())
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let sem_label = format!("{} {} Sem", req.course_name.trim(), req.semester_num);
    let sem_id: i64 = sqlx::query_scalar(
        "INSERT INTO semesters (branch_id, number, label) VALUES (?, ?, ?)
         ON CONFLICT(branch_id, number) DO UPDATE SET label = excluded.label
         RETURNING id",
    )
    .bind(branch_id)
    .bind(req.semester_num)
    .bind(&sem_label)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let subject_id: i64 = sqlx::query_scalar(
        "INSERT INTO subjects (semester_id, code, name) VALUES (?, ?, ?)
         ON CONFLICT(semester_id, code) DO UPDATE SET name = excluded.name
         RETURNING id",
    )
    .bind(sem_id)
    .bind(req.subject_code.trim().to_uppercase())
    .bind(req.subject_name.trim())
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(HierarchyResponse {
        subject_id,
        message: format!("Saved subject {} ({})", req.subject_code, req.subject_name),
    }))
}

pub async fn upload_paper_multipart(
    _admin: AdminClaims,
    State(pool): State<SqlitePool>,
    mut multipart: Multipart,
) -> Result<Json<UploadPaperResponse>, (StatusCode, String)> {
    let mut subject_code = String::new();
    let mut year: i64 = 2024;
    let mut session = String::from("Dec 2024");
    let mut exam_type = String::from("End-Sem");
    let mut marks: i64 = 70;
    let mut pdf_bytes: Option<(String, Vec<u8>)> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?
    {
        let name = field.name().unwrap_or_default().to_string();
        match name.as_str() {
            "subject_code" => subject_code = field.text().await.unwrap_or_default(),
            "year" => {
                year = field.text().await.unwrap_or_default().parse().unwrap_or(2024);
            }
            "session" => session = field.text().await.unwrap_or_default(),
            "exam_type" => exam_type = field.text().await.unwrap_or_default(),
            "marks" => {
                marks = field.text().await.unwrap_or_default().parse().unwrap_or(70);
            }
            "file" => {
                let fname = field.file_name().unwrap_or("paper.pdf").to_string();
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

                if bytes.len() > MAX_PDF_BYTES {
                    return Err((StatusCode::PAYLOAD_TOO_LARGE, "PDF exceeds 25 MB limit".to_string()));
                }
                if !fname.to_lowercase().ends_with(".pdf") || !bytes.starts_with(b"%PDF-") {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "Only valid PDF files (%PDF-) are allowed".to_string(),
                    ));
                }
                pdf_bytes = Some((fname, bytes.to_vec()));
            }
            _ => {}
        }
    }

    let (raw_fname, data) = pdf_bytes.ok_or_else(|| {
        (StatusCode::BAD_REQUEST, "Missing PDF file field 'file'".to_string())
    })?;

    let subject_id: i64 = sqlx::query_scalar(
        "SELECT id FROM subjects WHERE UPPER(code) = UPPER(?) LIMIT 1",
    )
    .bind(subject_code.trim())
    .fetch_optional(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            format!("Subject code '{}' not found. Add it first in Hierarchy.", subject_code),
        )
    })?;

    let uploads_dir = std::env::var("UPLOADS_DIR").unwrap_or_else(|_| "uploads".to_string());
    let upload_dir = PathBuf::from(&uploads_dir);
    tokio::fs::create_dir_all(&upload_dir)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let safe_name = format!(
        "{}_{}_{}",
        subject_code.trim().to_lowercase(),
        year,
        sanitize_filename(&raw_fname)
    );
    let dest_path = upload_dir.join(&safe_name);

    let mut file = tokio::fs::File::create(&dest_path)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    file.write_all(&data)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let pdf_url = format!("/uploads/{safe_name}");
    let paper_id: i64 = sqlx::query_scalar(
        "INSERT INTO papers (subject_id, year, session, exam_type, pdf_url, marks)
         VALUES (?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(subject_id)
    .bind(year)
    .bind(session.trim())
    .bind(exam_type.trim())
    .bind(&pdf_url)
    .bind(marks)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(UploadPaperResponse {
        id: paper_id,
        pdf_url,
        message: format!("Uploaded Question Paper PDF & registered paper #{paper_id}"),
    }))
}

pub async fn update_paper(
    _admin: AdminClaims,
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    Json(req): Json<UpdatePaperRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let rows = sqlx::query(
        "UPDATE papers
         SET year = COALESCE(?, year),
             session = COALESCE(?, session),
             exam_type = COALESCE(?, exam_type),
             marks = COALESCE(?, marks)
         WHERE id = ?",
    )
    .bind(req.year)
    .bind(req.session)
    .bind(req.exam_type)
    .bind(req.marks)
    .bind(id)
    .execute(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .rows_affected();

    if rows == 0 {
        return Err((StatusCode::NOT_FOUND, format!("Paper {id} not found")));
    }

    Ok(Json(serde_json::json!({ "id": id, "updated": true })))
}

pub async fn delete_paper(
    _admin: AdminClaims,
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let pdf_url: Option<String> = sqlx::query_scalar("SELECT pdf_url FROM papers WHERE id = ?")
        .bind(id)
        .fetch_optional(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let rows = sqlx::query("DELETE FROM papers WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .rows_affected();

    if rows == 0 {
        return Err((StatusCode::NOT_FOUND, format!("Paper {id} not found")));
    }

    if let Some(url) = pdf_url {
        if let Some(rel) = url.strip_prefix('/') {
            if rel.starts_with("uploads/") {
                let _ = tokio::fs::remove_file(rel).await;
            }
        }
    }

    Ok(Json(serde_json::json!({ "id": id, "deleted": true })))
}

pub async fn delete_university(
    _admin: AdminClaims,
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let rows = sqlx::query("DELETE FROM universities WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .rows_affected();

    if rows == 0 {
        return Err((StatusCode::NOT_FOUND, format!("University {id} not found")));
    }

    Ok(Json(serde_json::json!({ "id": id, "deleted": true })))
}
