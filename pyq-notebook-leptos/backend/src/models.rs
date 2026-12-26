use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, FromRow)]
pub struct UniversityDto {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub city: String,
    pub state: String,
}

#[derive(Debug, Deserialize)]
pub struct PaperQuery {
    pub univ: Option<String>,
    pub branch: Option<String>,
    pub sem: Option<i64>,
    pub q: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct FileQuery {
    pub download: Option<bool>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PaperSummaryDto {
    pub id: i64,
    pub code: String,
    pub subject: String,
    pub year: i64,
    pub session: String,
    pub exam_type: String,
    pub branch_code: String,
    pub semester_num: i64,
    pub semester_label: String,
    pub university_slug: String,
    pub university_badge: String,
    pub pdf_url: String,
    pub solution_status: String,
    pub marks: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PaperDetailDto {
    pub id: i64,
    pub code: String,
    pub subject: String,
    pub year: i64,
    pub session: String,
    pub exam_type: String,
    pub branch_code: String,
    pub branch_name: String,
    pub semester_num: i64,
    pub semester_label: String,
    pub university_name: String,
    pub pdf_url: String,
    pub solution_status: String,
    pub solution_preview: String,
    pub marks: i64,
}
