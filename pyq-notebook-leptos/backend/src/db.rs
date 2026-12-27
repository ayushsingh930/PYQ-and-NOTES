use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};

const INIT_SQL: &str = include_str!("../migrations/001_init.sql");

pub async fn init_db(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect(database_url)
        .await?;

    sqlx::raw_sql(INIT_SQL).execute(&pool).await?;
    seed_rgpv_data(&pool).await?;

    Ok(pool)
}

async fn seed_rgpv_data(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let existing_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM papers")
        .fetch_one(pool)
        .await?;

    if existing_count.0 > 0 {
        return Ok(());
    }

    let univ_id: i64 = sqlx::query_scalar(
        "INSERT INTO universities (slug, name, city, state) VALUES (?, ?, ?, ?) RETURNING id",
    )
    .bind("rgpv")
    .bind("Rajiv Gandhi Proudyogiki Vishwavidyalaya (RGPV)")
    .bind("Bhopal")
    .bind("Madhya Pradesh")
    .fetch_one(pool)
    .await?;

    let upcoming_univs = [
        ("aktu", "Dr. A.P.J. Abdul Kalam Technical University (AKTU)", "Lucknow", "Uttar Pradesh"),
        ("sppu", "Savitribai Phule Pune University (SPPU)", "Pune", "Maharashtra"),
        ("vtu", "Visvesvaraya Technological University (VTU)", "Belagavi", "Karnataka"),
    ];
    for (slug, name, city, state) in upcoming_univs {
        sqlx::query("INSERT INTO universities (slug, name, city, state) VALUES (?, ?, ?, ?)")
            .bind(slug)
            .bind(name)
            .bind(city)
            .bind(state)
            .execute(pool)
            .await?;
    }

    let course_id: i64 = sqlx::query_scalar(
        "INSERT INTO courses (university_id, slug, name, duration_years) VALUES (?, ?, ?, ?) RETURNING id",
    )
    .bind(univ_id)
    .bind("btech")
    .bind("B.Tech")
    .bind(4_i64)
    .fetch_one(pool)
    .await?;

    let branches = [
        ("CS", "Computer Science & Engineering"),
        ("IT", "Information Technology"),
        ("ME", "Mechanical Engineering"),
        ("CE", "Civil Engineering"),
        ("EC", "Electronics & Communication"),
        ("EE", "Electrical Engineering"),
    ];

    let sem_labels = [
        (1, "B.Tech 1st Sem"),
        (2, "B.Tech 2nd Sem"),
        (3, "B.Tech 3rd Sem"),
        (4, "B.Tech 4th Sem"),
        (5, "B.Tech 5th Sem"),
        (6, "B.Tech 6th Sem"),
        (7, "B.Tech 7th Sem"),
        (8, "B.Tech 8th Sem"),
    ];

    let mut sem_ids: std::collections::HashMap<(&str, i64), i64> = std::collections::HashMap::new();

    for (code, name) in branches {
        let branch_id: i64 = sqlx::query_scalar(
            "INSERT INTO branches (course_id, code, name) VALUES (?, ?, ?) RETURNING id",
        )
        .bind(course_id)
        .bind(code)
        .bind(name)
        .fetch_one(pool)
        .await?;

        for (num, label) in sem_labels {
            let sem_id: i64 = sqlx::query_scalar(
                "INSERT INTO semesters (branch_id, number, label) VALUES (?, ?, ?) RETURNING id",
            )
            .bind(branch_id)
            .bind(num)
            .bind(label)
            .fetch_one(pool)
            .await?;
            sem_ids.insert((code, num), sem_id);
        }
    }

    // (branch, sem, subject_code, subject_name, year, session, exam_type)
    let seed_papers = [
        ("CS", 1, "MA-110", "Mathematics-I", 2022, "Dec 2022", "End-Sem"),
        ("CS", 2, "BT-201", "Engineering Physics", 2023, "June 2023", "End-Sem"),
        ("CS", 3, "CS-303", "Data Structures", 2021, "Dec 2021", "End-Sem"),
        ("CS", 4, "CS-402", "Analysis & Design of Algorithms", 2024, "June 2024", "End-Sem"),
        ("CS", 4, "CS-402", "Analysis & Design of Algorithms", 2019, "May 2019", "End-Sem"),
        ("CS", 5, "CS-501", "Theory of Computation", 2023, "Dec 2023", "End-Sem"),
        ("CS", 5, "CS-501", "Theory of Computation", 2018, "Nov 2018", "End-Sem"),
        ("CS", 5, "CS-502", "Database Management Systems", 2024, "Oct 2024", "Mid-Sem"),
        ("CS", 6, "CS-601", "Machine Learning", 2023, "May 2023", "Gate-level"),
        ("CS", 7, "CS-701", "Software Architectures", 2022, "Dec 2022", "End-Sem"),
        ("CS", 8, "CS-801", "Internet of Things", 2024, "May 2024", "End-Sem"),
        ("IT", 5, "IT-502", "Database Management Systems", 2024, "May 2024", "End-Sem"),
        ("IT", 6, "IT-601", "Computer Networks", 2024, "May 2024", "Gate-level"),
        ("EC", 3, "EC-303", "Digital Electronics", 2023, "Dec 2023", "End-Sem"),
        ("ME", 4, "ME-401", "Engineering Thermodynamics", 2023, "Dec 2023", "End-Sem"),
        ("CE", 5, "CE-503", "Structural Analysis", 2022, "Dec 2022", "End-Sem"),
        ("EE", 4, "EE-402", "Power Systems", 2021, "Dec 2021", "End-Sem"),
    ];

    for (branch, sem, sub_code, sub_name, year, session, exam_type) in seed_papers {
        let sem_id = sem_ids[&(branch, sem)];

        let subject_id: i64 = sqlx::query_scalar(
            "INSERT INTO subjects (semester_id, code, name) VALUES (?, ?, ?)
             ON CONFLICT(semester_id, code) DO UPDATE SET name = excluded.name
             RETURNING id",
        )
        .bind(sem_id)
        .bind(sub_code)
        .bind(sub_name)
        .fetch_one(pool)
        .await?;

        let pdf_url = format!(
            "/assets/papers/rgpv/{}/{}_{}.pdf",
            branch.to_lowercase(),
            sub_code.to_lowercase(),
            year
        );

        sqlx::query(
            "INSERT INTO papers (subject_id, year, session, exam_type, pdf_url, marks)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(subject_id)
        .bind(year)
        .bind(session)
        .bind(exam_type)
        .bind(pdf_url)
        .bind(if exam_type == "Mid-Sem" { 20_i64 } else { 70_i64 })
        .execute(pool)
        .await?;
    }

    Ok(())
}
