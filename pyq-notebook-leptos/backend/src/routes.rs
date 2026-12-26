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
            'RGPV' AS university_badge,
            p.pdf_url,
            p.solution_status,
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
            p.solution_status,
            p.solution_preview,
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
            p.solution_status,
            p.solution_preview,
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

    let filename = format!(
        "{}_{}_RGPV.pdf",
        paper.code,
        paper.session.replace(' ', "_")
    );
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

    // Stream physical PDF from disk if present; otherwise stream a valid generated PDF
    let local_path = paper.pdf_url.trim_start_matches('/');
    if let Ok(file) = tokio::fs::File::open(local_path).await {
        let stream = ReaderStream::new(file);
        let body = Body::from_stream(stream);
        return Response::builder()
            .status(StatusCode::OK)
            .body(body)
            .map(|mut resp| {
                *resp.headers_mut() = headers;
                resp
            })
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()));
    }

    let pdf_bytes = build_minimal_rgpv_pdf(&paper);
    Response::builder()
        .status(StatusCode::OK)
        .body(Body::from(pdf_bytes))
        .map(|mut resp| {
            *resp.headers_mut() = headers;
            resp
        })
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

fn pdf_escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('(', "\\(")
        .replace(')', "\\)")
}

fn build_minimal_rgpv_pdf(paper: &PaperDetailDto) -> Vec<u8> {
    let line1 = pdf_escape(&format!("{} - {}", paper.university_name, paper.semester_label));
    let line2 = pdf_escape(&format!(
        "{}: {} ({}) | {} | {} Marks",
        paper.code, paper.subject, paper.session, paper.exam_type, paper.marks
    ));
    let line3 = pdf_escape(&format!("Branch: {} ({})", paper.branch_name, paper.branch_code));
    let line4 = pdf_escape("Note: Attempt any five questions. All questions carry equal marks.");
    let line5 = pdf_escape(&format!("Verified Solution Summary: {}", paper.solution_preview));

    let content = format!(
        "BT\n/F1 14 Tf\n50 760 Td\n({line1}) Tj\n0 -24 Td\n/F1 12 Tf\n({line2}) Tj\n0 -20 Td\n/F1 10 Tf\n({line3}) Tj\n0 -22 Td\n({line4}) Tj\n0 -28 Td\n({line5}) Tj\nET\n"
    );

    let obj1 = "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n";
    let obj2 = "2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n";
    let obj3 = "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>\nendobj\n";
    let obj4 = format!(
        "4 0 obj\n<< /Length {} >>\nstream\n{content}endstream\nendobj\n",
        content.len()
    );
    let obj5 = "5 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n";

    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets = Vec::with_capacity(5);

    for obj in [obj1, obj2, obj3, obj4.as_str(), obj5] {
        offsets.push(pdf.len());
        pdf.push_str(obj);
    }

    let xref_offset = pdf.len();
    pdf.push_str("xref\n0 6\n0000000000 65535 f \n");
    for off in offsets {
        pdf.push_str(&format!("{off:010} 00000 n \n"));
    }
    pdf.push_str(&format!(
        "trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n"
    ));

    pdf.into_bytes()
}
