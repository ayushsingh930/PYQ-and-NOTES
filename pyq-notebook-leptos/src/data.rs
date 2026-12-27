use gloo_net::http::Request;
use serde::Deserialize;

pub const API_BASE: &str = "";

pub const NAV_LINKS: [&str; 2] = ["Home", "Universities"];

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct UniversityDto {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub city: String,
    pub state: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ApiPaper {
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
    pub marks: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ApiPaperDetail {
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
    pub marks: i64,
}

pub async fn fetch_universities() -> Result<Vec<UniversityDto>, String> {
    let url = format!("{API_BASE}/api/universities");
    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;

    if !resp.ok() {
        return Err(format!("API returned status {}", resp.status()));
    }

    resp.json::<Vec<UniversityDto>>()
        .await
        .map_err(|e| format!("JSON parse error: {e}"))
}

pub async fn fetch_papers(
    univ_slug: Option<String>,
    branch: Option<String>,
    sem_num: Option<i64>,
) -> Result<Vec<ApiPaper>, String> {
    let mut params = Vec::new();
    if let Some(u) = univ_slug.filter(|s| !s.is_empty()) {
        params.push(format!("univ={}", u.to_lowercase()));
    }
    if let Some(b) = branch.filter(|s| !s.is_empty()) {
        params.push(format!("branch={}", b.to_lowercase()));
    }
    if let Some(s) = sem_num {
        params.push(format!("sem={s}"));
    }

    let query_str = if params.is_empty() {
        String::new()
    } else {
        format!("?{}", params.join("&"))
    };

    let url = format!("{API_BASE}/api/papers{query_str}");
    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;

    if !resp.ok() {
        return Err(format!("API returned status {}", resp.status()));
    }

    resp.json::<Vec<ApiPaper>>()
        .await
        .map_err(|e| format!("JSON parse error: {e}"))
}

pub async fn fetch_paper_detail(id: i64) -> Result<ApiPaperDetail, String> {
    let url = format!("{API_BASE}/api/papers/{id}");
    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;

    if !resp.ok() {
        return Err(format!("API returned status {}", resp.status()));
    }

    resp.json::<ApiPaperDetail>()
        .await
        .map_err(|e| format!("JSON parse error: {e}"))
}
