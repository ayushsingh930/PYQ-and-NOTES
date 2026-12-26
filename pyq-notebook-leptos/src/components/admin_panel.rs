use gloo_net::http::Request;
use leptos::*;
use serde::{Deserialize, Serialize};
use web_sys::FormData;

use crate::data::{ApiPaper, API_BASE};

#[derive(Serialize)]
struct LoginReq {
    username: String,
    password: String,
}

#[derive(Deserialize)]
struct LoginResp {
    token: String,
    username: String,
}

#[derive(Serialize)]
struct HierarchyReq {
    university_slug: String,
    university_name: String,
    city: String,
    state: String,
    course_slug: String,
    course_name: String,
    branch_code: String,
    branch_name: String,
    semester_num: i64,
    subject_code: String,
    subject_name: String,
}

#[component]
pub fn AdminPanel(
    papers: Signal<Vec<ApiPaper>>,
    on_refresh_papers: Callback<()>,
    on_back_home: Callback<()>,
) -> impl IntoView {
    let (jwt_token, set_jwt_token) = create_signal(Option::<String>::None);
    let (admin_user, set_admin_user) = create_signal(String::new());
    let (status_banner, set_status_banner) = create_signal(Option::<String>::None);

    // Login form state
    let (login_user, set_login_user) = create_signal("admin".to_string());
    let (login_pass, set_login_pass) = create_signal(String::new());

    // Hierarchy form state
    let (univ_slug, set_univ_slug) = create_signal("rgpv".to_string());
    let (univ_name, set_univ_name) = create_signal("Rajiv Gandhi Proudyogiki Vishwavidyalaya (RGPV)".to_string());
    let (city, set_city) = create_signal("Bhopal".to_string());
    let (state_name, set_state_name) = create_signal("Madhya Pradesh".to_string());
    let (course_slug, set_course_slug) = create_signal("btech".to_string());
    let (course_name, set_course_name) = create_signal("B.Tech".to_string());
    let (branch_code, set_branch_code) = create_signal("CS".to_string());
    let (branch_name, set_branch_name) = create_signal("Computer Science & Engineering".to_string());
    let (sem_num, set_sem_num) = create_signal(5_i64);
    let (sub_code, set_sub_code) = create_signal(String::new());
    let (sub_name, set_sub_name) = create_signal(String::new());

    // Upload PDF form state
    let (up_subject_code, set_up_subject_code) = create_signal("CS-501".to_string());
    let (up_year, set_up_year) = create_signal("2024".to_string());
    let (up_session, set_up_session) = create_signal("Dec 2024".to_string());
    let (up_exam_type, set_up_exam_type) = create_signal("End-Sem".to_string());
    let (up_notes, set_up_notes) = create_signal(String::new());
    let (selected_file, set_selected_file) = create_signal(Option::<web_sys::File>::None);
    let (upload_progress, set_upload_progress) = create_signal(0_u8);
    let (is_dragging, set_is_dragging) = create_signal(false);

    let do_login = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        let u = login_user.get();
        let p = login_pass.get();
        spawn_local(async move {
            let resp = Request::post(&format!("{API_BASE}/api/admin/login"))
                .json(&LoginReq { username: u, password: p })
                .unwrap()
                .send()
                .await;

            match resp {
                Ok(r) if r.ok() => {
                    if let Ok(data) = r.json::<LoginResp>().await {
                        set_admin_user.set(data.username);
                        set_jwt_token.set(Some(data.token));
                        set_status_banner.set(Some("Authenticated as Admin.".to_string()));
                    }
                }
                _ => set_status_banner.set(Some("Invalid credentials or backend offline.".to_string())),
            }
        });
    };

    let do_save_hierarchy = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        let Some(token) = jwt_token.get() else { return; };
        let req = HierarchyReq {
            university_slug: univ_slug.get(),
            university_name: univ_name.get(),
            city: city.get(),
            state: state_name.get(),
            course_slug: course_slug.get(),
            course_name: course_name.get(),
            branch_code: branch_code.get(),
            branch_name: branch_name.get(),
            semester_num: sem_num.get(),
            subject_code: sub_code.get(),
            subject_name: sub_name.get(),
        };

        spawn_local(async move {
            let resp = Request::post(&format!("{API_BASE}/api/admin/hierarchy"))
                .header("Authorization", &format!("Bearer {token}"))
                .json(&req)
                .unwrap()
                .send()
                .await;

            match resp {
                Ok(r) if r.ok() => {
                    set_status_banner.set(Some("Hierarchy & subject saved to SQLite.".to_string()));
                }
                _ => set_status_banner.set(Some("Failed to save hierarchy.".to_string())),
            }
        });
    };

    let do_upload_pdf = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        let Some(token) = jwt_token.get() else { return; };
        let Some(file) = selected_file.get() else {
            set_status_banner.set(Some("Please select or drop a PDF file first.".to_string()));
            return;
        };

        set_upload_progress.set(35);
        let fd = FormData::new().unwrap();
        let _ = fd.append_with_str("subject_code", &up_subject_code.get());
        let _ = fd.append_with_str("year", &up_year.get());
        let _ = fd.append_with_str("session", &up_session.get());
        let _ = fd.append_with_str("exam_type", &up_exam_type.get());
        let _ = fd.append_with_str("solution_preview", &up_notes.get());
        let _ = fd.append_with_blob("file", &file);

        spawn_local(async move {
            set_upload_progress.set(70);
            let resp = Request::post(&format!("{API_BASE}/api/admin/papers"))
                .header("Authorization", &format!("Bearer {token}"))
                .body(fd)
                .unwrap()
                .send()
                .await;

            match resp {
                Ok(r) if r.ok() => {
                    set_upload_progress.set(100);
                    set_status_banner.set(Some("PDF uploaded to /uploads & saved to SQLite!".to_string()));
                    on_refresh_papers.call(());
                }
                _ => {
                    set_upload_progress.set(0);
                    set_status_banner.set(Some("Upload failed (ensure valid PDF <= 25MB & subject exists).".to_string()));
                }
            }
        });
    };

    let mark_verified = move |id: i64| {
        let Some(token) = jwt_token.get() else { return; };
        spawn_local(async move {
            let body = serde_json::json!({ "solution_status": "Verified" });
            let resp = Request::patch(&format!("{API_BASE}/api/admin/papers/{id}"))
                .header("Authorization", &format!("Bearer {token}"))
                .json(&body)
                .unwrap()
                .send()
                .await;
            if let Ok(r) = resp {
                if r.ok() {
                    set_status_banner.set(Some(format!("Paper #{id} marked as Verified.")));
                    on_refresh_papers.call(());
                }
            }
        });
    };

    let delete_paper = move |id: i64| {
        let Some(token) = jwt_token.get() else { return; };
        spawn_local(async move {
            let resp = Request::delete(&format!("{API_BASE}/api/admin/papers/{id}"))
                .header("Authorization", &format!("Bearer {token}"))
                .send()
                .await;
            if let Ok(r) = resp {
                if r.ok() {
                    set_status_banner.set(Some(format!("Paper #{id} deleted.")));
                    on_refresh_papers.call(());
                }
            }
        });
    };

    view! {
        <div class="min-h-screen flex flex-col bg-[#0B192C]">
            // Admin Top Navy Toolbar
            <header class="sticky top-0 z-40 border-b border-slate-400/20 bg-[#0B192C]/95 px-6 py-3 text-white shadow-lg">
                <div class="mx-auto flex max-w-[1380px] items-center justify-between gap-4">
                    <div class="flex items-center gap-3">
                        <button
                            type="button"
                            class="gpu-press rounded-lg border border-slate-400/25 bg-white/10 px-3 py-1.5 text-xs font-medium hover:bg-white/15"
                            on:click=move |_| on_back_home.call(())
                        >
                            "← Back to Archive"
                        </button>
                        <div>
                            <span class="font-mono text-[10px] tracking-widest text-blue-300">"ADMIN CONSOLE · /admin"</span>
                            <h1 class="text-sm font-bold">"PYQ NOTEBOOK — Secure Management"</h1>
                        </div>
                    </div>
                    {move || jwt_token.get().map(|_| view! {
                        <div class="flex items-center gap-3">
                            <span class="font-mono text-xs text-emerald-300">{format!("Signed in: {}", admin_user.get())}</span>
                            <button
                                type="button"
                                class="rounded-md bg-red-600/80 px-2.5 py-1 text-xs font-semibold hover:bg-red-600"
                                on:click=move |_| set_jwt_token.set(None)
                            >
                                "Logout"
                            </button>
                        </div>
                    })}
                </div>
            </header>

            <main class="flex-1 px-4 py-6 sm:px-7">
                <div class="ruled-notebook-paper relative mx-auto max-w-[1200px] rounded-xl p-6 pl-14 shadow-2xl">
                    <div class="pointer-events-none absolute inset-y-0 left-10 w-1 border-l border-red-600/30 border-r border-red-600/15" aria-hidden="true"></div>

                    {move || status_banner.get().map(|msg| view! {
                        <div class="mb-4 rounded-lg border border-blue-300 bg-blue-50 px-4 py-2 text-xs font-semibold text-blue-900">
                            {msg}
                        </div>
                    })}

                    {move || {
                        if jwt_token.get().is_none() {
                            return view! {
                                <form on:submit=do_login class="mx-auto my-10 max-w-sm rounded-xl border border-slate-300 bg-white/95 p-6 shadow-md space-y-4">
                                    <h2 class="text-base font-bold text-slate-900">"Admin Login (JWT Protected)"</h2>
                                    <label class="block text-xs font-semibold text-slate-700">
                                        "Username"
                                        <input
                                            type="text"
                                            required
                                            class="mt-1 h-9 w-full rounded-md border border-slate-300 px-3 text-xs"
                                            prop:value=login_user
                                            on:input=move |ev| set_login_user.set(event_target_value(&ev))
                                        />
                                    </label>
                                    <label class="block text-xs font-semibold text-slate-700">
                                        "Password"
                                        <input
                                            type="password"
                                            required
                                            placeholder="Default: rgpv@2026"
                                            class="mt-1 h-9 w-full rounded-md border border-slate-300 px-3 text-xs"
                                            prop:value=login_pass
                                            on:input=move |ev| set_login_pass.set(event_target_value(&ev))
                                        />
                                    </label>
                                    <button type="submit" class="gpu-press w-full rounded-lg bg-[#0B192C] py-2 text-xs font-semibold text-white hover:bg-[#162f52]">
                                        "Sign In to Admin Panel"
                                    </button>
                                </form>
                            }.into_view();
                        }

                        view! {
                            <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
                                // Form 1: Add University / Course / Branch / Sem / Subject
                                <form on:submit=do_save_hierarchy class="rounded-xl border border-slate-300 bg-white/90 p-5 shadow-sm space-y-3">
                                    <h2 class="text-sm font-bold text-slate-900">"1. Add University, Branch, Semester & Subject"</h2>
                                    <div class="grid grid-cols-2 gap-2.5 text-xs">
                                        <input type="text" placeholder="Univ slug (rgpv)" class="h-8 rounded border border-slate-300 px-2.5" prop:value=univ_slug on:input=move |e| set_univ_slug.set(event_target_value(&e)) />
                                        <input type="text" placeholder="University Name" class="h-8 rounded border border-slate-300 px-2.5" prop:value=univ_name on:input=move |e| set_univ_name.set(event_target_value(&e)) />
                                        <input type="text" placeholder="City" class="h-8 rounded border border-slate-300 px-2.5" prop:value=city on:input=move |e| set_city.set(event_target_value(&e)) />
                                        <input type="text" placeholder="State" class="h-8 rounded border border-slate-300 px-2.5" prop:value=state_name on:input=move |e| set_state_name.set(event_target_value(&e)) />
                                        <input type="text" placeholder="Course slug (btech)" class="h-8 rounded border border-slate-300 px-2.5" prop:value=course_slug on:input=move |e| set_course_slug.set(event_target_value(&e)) />
                                        <input type="text" placeholder="Course Name (B.Tech)" class="h-8 rounded border border-slate-300 px-2.5" prop:value=course_name on:input=move |e| set_course_name.set(event_target_value(&e)) />
                                        <input type="text" placeholder="Branch (CS)" class="h-8 rounded border border-slate-300 px-2.5" prop:value=branch_code on:input=move |e| set_branch_code.set(event_target_value(&e)) />
                                        <input type="text" placeholder="Branch Name" class="h-8 rounded border border-slate-300 px-2.5" prop:value=branch_name on:input=move |e| set_branch_name.set(event_target_value(&e)) />
                                        <input type="number" min="1" max="8" placeholder="Semester (1-8)" class="h-8 rounded border border-slate-300 px-2.5" prop:value=move || sem_num.get().to_string() on:input=move |e| set_sem_num.set(event_target_value(&e).parse().unwrap_or(5)) />
                                        <input type="text" required placeholder="Subject Code (e.g. CS-504)" class="h-8 rounded border border-slate-300 px-2.5" prop:value=sub_code on:input=move |e| set_sub_code.set(event_target_value(&e)) />
                                    </div>
                                    <input type="text" required placeholder="Subject Name (e.g. Internet & Web Technology)" class="h-8 w-full rounded border border-slate-300 px-2.5 text-xs" prop:value=sub_name on:input=move |e| set_sub_name.set(event_target_value(&e)) />
                                    <button type="submit" class="gpu-press rounded-lg bg-[#0B192C] px-4 py-2 text-xs font-semibold text-white hover:bg-[#162f52]">
                                        "Save Hierarchy"
                                    </button>
                                </form>

                                // Form 2: Drag-and-Drop PDF Upload
                                <form on:submit=do_upload_pdf class="rounded-xl border border-slate-300 bg-white/90 p-5 shadow-sm space-y-3">
                                    <h2 class="text-sm font-bold text-slate-900">"2. Upload Real PDF & Solution Notes"</h2>
                                    <div class="grid grid-cols-2 gap-2.5 text-xs">
                                        <input type="text" required placeholder="Subject Code (CS-501)" class="h-8 rounded border border-slate-300 px-2.5" prop:value=up_subject_code on:input=move |e| set_up_subject_code.set(event_target_value(&e)) />
                                        <input type="number" required placeholder="Year (2024)" class="h-8 rounded border border-slate-300 px-2.5" prop:value=up_year on:input=move |e| set_up_year.set(event_target_value(&e)) />
                                        <input type="text" required placeholder="Session (Dec 2024)" class="h-8 rounded border border-slate-300 px-2.5" prop:value=up_session on:input=move |e| set_up_session.set(event_target_value(&e)) />
                                        <input type="text" required placeholder="Exam Type (End-Sem)" class="h-8 rounded border border-slate-300 px-2.5" prop:value=up_exam_type on:input=move |e| set_up_exam_type.set(event_target_value(&e)) />
                                    </div>
                                    <textarea rows="2" placeholder="Solution Markdown / Notes summary..." class="w-full rounded border border-slate-300 p-2 text-xs" prop:value=up_notes on:input=move |e| set_up_notes.set(event_target_value(&e))></textarea>

                                    // Drag-and-Drop Zone
                                    <div
                                        class=move || {
                                            if is_dragging.get() {
                                                "rounded-lg border-2 border-dashed border-blue-600 bg-blue-50 p-4 text-center text-xs"
                                            } else {
                                                "rounded-lg border-2 border-dashed border-slate-300 bg-slate-50 p-4 text-center text-xs"
                                            }
                                        }
                                        on:dragover=move |ev: web_sys::DragEvent| {
                                            ev.prevent_default();
                                            set_is_dragging.set(true);
                                        }
                                        on:dragleave=move |_| set_is_dragging.set(false)
                                        on:drop=move |ev: web_sys::DragEvent| {
                                            ev.prevent_default();
                                            set_is_dragging.set(false);
                                            if let Some(dt) = ev.data_transfer() {
                                                if let Some(files) = dt.files() {
                                                    set_selected_file.set(files.get(0));
                                                }
                                            }
                                        }
                                    >
                                        <p class="font-medium text-slate-700">
                                            {move || match selected_file.get() {
                                                Some(f) => format!("Selected: {}", f.name()),
                                                None => "Drag & drop PDF here, or choose file below".to_string(),
                                            }}
                                        </p>
                                        <input
                                            type="file"
                                            accept=".pdf,application/pdf"
                                            class="mt-2 text-[11px]"
                                            on:change=move |ev| {
                                                let input: web_sys::HtmlInputElement = event_target(&ev);
                                                if let Some(files) = input.files() {
                                                    set_selected_file.set(files.get(0));
                                                }
                                            }
                                        />
                                    </div>

                                    {move || {
                                        let pct = upload_progress.get();
                                        if pct > 0 {
                                            view! {
                                                <div class="h-2 w-full overflow-hidden rounded-full bg-slate-200">
                                                    <div class="h-full bg-blue-600 transition-all duration-300" style=format!("width: {pct}%")></div>
                                                </div>
                                            }.into_view()
                                        } else {
                                            ().into_view()
                                        }
                                    }}

                                    <button type="submit" class="gpu-press rounded-lg bg-blue-700 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-600">
                                        "Upload PDF to /uploads"
                                    </button>
                                </form>
                            </div>

                            // Table 3: Manage / Verify / Delete Papers
                            <div class="mt-6 rounded-xl border border-slate-300 bg-white/95 p-5 shadow-sm">
                                <h2 class="mb-3 text-sm font-bold text-slate-900">"3. Manage Question Papers"</h2>
                                <div class="space-y-2">
                                    {move || papers.get().into_iter().map(|p| {
                                        let pid = p.id;
                                        view! {
                                            <div class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-slate-200 px-3.5 py-2.5 text-xs">
                                                <div>
                                                    <span class="font-semibold text-slate-900">{format!("{}: {} ({})", p.code, p.subject, p.session)}</span>
                                                    <span class="ml-2 font-mono text-[11px] text-slate-500">{format!("[{}]", p.solution_status)}</span>
                                                </div>
                                                <div class="flex items-center gap-2">
                                                    <button
                                                        type="button"
                                                        class="gpu-press rounded bg-emerald-600 px-2.5 py-1 font-semibold text-white hover:bg-emerald-500"
                                                        on:click=move |_| mark_verified(pid)
                                                    >
                                                        "Mark Verified"
                                                    </button>
                                                    <button
                                                        type="button"
                                                        class="gpu-press rounded bg-red-600 px-2.5 py-1 font-semibold text-white hover:bg-red-500"
                                                        on:click=move |_| delete_paper(pid)
                                                    >
                                                        "Delete"
                                                    </button>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        }.into_view()
                    }}
                </div>
            </main>
        </div>
    }
}
