use gloo_net::http::Request;
use serde::Deserialize;

pub const API_BASE: &str = "http://127.0.0.1:3001";

pub const BRANCHES: [&str; 6] = ["CS", "IT", "ME", "CE", "EC", "EE"];
pub const SEMESTERS: [&str; 8] = ["1st", "2nd", "3rd", "4th", "5th", "6th", "7th", "8th"];
pub const NAV_LINKS: [&str; 4] = ["Home", "Universities", "Courses", "Saved"];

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
    pub solution_status: String,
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
    pub solution_status: String,
    pub solution_preview: String,
    pub marks: i64,
}

pub fn sem_label_to_num(label: &str) -> Option<i64> {
    match label {
        "1st" => Some(1),
        "2nd" => Some(2),
        "3rd" => Some(3),
        "4th" => Some(4),
        "5th" => Some(5),
        "6th" => Some(6),
        "7th" => Some(7),
        "8th" => Some(8),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UniversityInfo {
    pub slug: &'static str,
    pub short_name: &'static str,
    pub full_name: &'static str,
    pub location: &'static str,
    pub is_live: bool,
}

pub const UNIVERSITIES: [UniversityInfo; 4] = [
    UniversityInfo {
        slug: "rgpv",
        short_name: "RGPV Bhopal",
        full_name: "Rajiv Gandhi Proudyogiki Vishwavidyalaya",
        location: "Bhopal, M.P.",
        is_live: true,
    },
    UniversityInfo {
        slug: "aktu",
        short_name: "AKTU Lucknow",
        full_name: "Dr. A.P.J. Abdul Kalam Technical University",
        location: "Lucknow, U.P.",
        is_live: false,
    },
    UniversityInfo {
        slug: "sppu",
        short_name: "SPPU Pune",
        full_name: "Savitribai Phule Pune University",
        location: "Pune, M.H.",
        is_live: false,
    },
    UniversityInfo {
        slug: "vtu",
        short_name: "VTU Belagavi",
        full_name: "Visvesvaraya Technological University",
        location: "Belagavi, K.A.",
        is_live: false,
    },
];

pub fn university_by_slug(slug: &str) -> UniversityInfo {
    UNIVERSITIES
        .iter()
        .find(|u| u.slug.eq_ignore_ascii_case(slug))
        .cloned()
        .unwrap_or_else(|| UNIVERSITIES[0].clone())
}

pub async fn fetch_papers(
    univ_slug: String,
    branch: Option<&'static str>,
    sem_label: Option<&'static str>,
) -> Result<Vec<ApiPaper>, String> {
    let mut params = vec![format!("univ={}", univ_slug.to_lowercase())];
    if let Some(b) = branch {
        params.push(format!("branch={}", b.to_lowercase()));
    }
    if let Some(s_num) = sem_label.and_then(sem_label_to_num) {
        params.push(format!("sem={s_num}"));
    }

    let url = format!("{API_BASE}/api/papers?{}", params.join("&"));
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
