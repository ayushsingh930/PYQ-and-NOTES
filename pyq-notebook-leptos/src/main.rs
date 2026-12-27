mod components;
mod data;
mod search;

use leptos::*;

use components::{
    admin_panel::AdminPanel,
    command_palette::CommandPalette,
    navbar::Navbar,
    notebook_body::NotebookBody,
    paper_viewer::PaperViewer,
    sidebar::Sidebar,
};
use data::{fetch_paper_detail, fetch_papers, fetch_universities};
use search::fuzzy_match_score;

fn initial_paper_id_from_url() -> Option<i64> {
    let path = window().location().pathname().ok()?;
    path.strip_prefix("/paper/")?.parse::<i64>().ok()
}

fn initial_is_admin_from_url() -> bool {
    window()
        .location()
        .pathname()
        .map(|p| p == "/admin" || p.starts_with("/admin/"))
        .unwrap_or(false)
}

fn initial_univ_from_url() -> Option<String> {
    let path = window().location().pathname().ok()?;
    let slug = path.strip_prefix("/univ/")?.trim_matches('/').to_lowercase();
    if slug.is_empty() { None } else { Some(slug) }
}

fn push_url_path(path: &str) {
    if let Ok(history) = window().history() {
        let _ = history.push_state_with_url(&leptos::wasm_bindgen::JsValue::NULL, "", Some(path));
    }
}

#[component]
fn App() -> impl IntoView {
    let (active_univ, set_active_univ) = create_signal(initial_univ_from_url());
    let (search_query, set_search_query) = create_signal(String::new());
    let (active_nav, set_active_nav) = create_signal("Home");
    let (selected_branch, set_selected_branch) = create_signal(Option::<String>::None);
    let (selected_semester, set_selected_semester) = create_signal(Option::<i64>::None);

    let (selected_paper_id, set_selected_paper_id) = create_signal(initial_paper_id_from_url());
    let (is_admin_view, set_is_admin_view) = create_signal(initial_is_admin_from_url());
    let (refresh_tick, set_refresh_tick) = create_signal(0_u64);
    let (palette_open, set_palette_open) = create_signal(false);

    window_event_listener(ev::keydown, move |ev| {
        if (ev.ctrl_key() || ev.meta_key()) && ev.key().eq_ignore_ascii_case("k") {
            ev.prevent_default();
            set_palette_open.update(|open| *open = !*open);
        }
    });

    let universities_resource = create_local_resource(
        move || refresh_tick.get(),
        |_| async move { fetch_universities().await },
    );

    let papers_resource = create_local_resource(
        move || (active_univ.get(), selected_branch.get(), selected_semester.get(), refresh_tick.get()),
        |(univ, branch, sem, _)| async move { fetch_papers(univ, branch, sem).await },
    );

    let detail_resource = create_local_resource(
        move || selected_paper_id.get(),
        |maybe_id| async move {
            match maybe_id {
                Some(id) => Some(fetch_paper_detail(id).await),
                None => None,
            }
        },
    );

    let is_loading = Signal::derive(move || papers_resource.loading().get());

    let universities = Signal::derive(move || match universities_resource.get() {
        Some(Ok(items)) => items,
        _ => Vec::new(),
    });

    let all_loaded_papers = Signal::derive(move || match papers_resource.get() {
        Some(Ok(items)) => items,
        _ => Vec::new(),
    });

    let available_branches = Signal::derive(move || {
        let mut set: Vec<String> = all_loaded_papers.get().into_iter().map(|p| p.branch_code).collect();
        set.sort();
        set.dedup();
        set
    });

    let available_semesters = Signal::derive(move || {
        let mut set: Vec<i64> = all_loaded_papers.get().into_iter().map(|p| p.semester_num).collect();
        set.sort();
        set.dedup();
        set
    });

    let visible_papers = Signal::derive(move || {
        let query = search_query.get();
        let mut scored: Vec<(i32, data::ApiPaper)> = all_loaded_papers
            .get()
            .into_iter()
            .filter_map(|p| {
                let hay = format!("{} {} {} {} {}", p.code, p.subject, p.year, p.branch_code, p.exam_type);
                fuzzy_match_score(&query, &hay).map(|score| (score, p))
            })
            .collect();

        if !query.trim().is_empty() {
            scored.sort_by(|a, b| b.0.cmp(&a.0));
        }
        scored.into_iter().map(|(_, p)| p).collect()
    });

    let on_reset = Callback::new(move |_| {
        set_active_univ.set(None);
        set_selected_branch.set(None);
        set_selected_semester.set(None);
        set_search_query.set(String::new());
        set_active_nav.set("Home");
        push_url_path("/");
    });

    let on_select_univ = Callback::new(move |slug: Option<String>| {
        match &slug {
            Some(s) => push_url_path(&format!("/univ/{s}")),
            None => push_url_path("/"),
        }
        set_active_univ.set(slug);
        set_active_nav.set("Home");
        set_selected_paper_id.set(None);
        set_is_admin_view.set(false);
    });

    let on_view_paper = Callback::new(move |id: i64| {
        push_url_path(&format!("/paper/{id}"));
        set_selected_paper_id.set(Some(id));
    });

    let on_back = Callback::new(move |_| {
        match active_univ.get() {
            Some(s) => push_url_path(&format!("/univ/{s}")),
            None => push_url_path("/"),
        }
        set_selected_paper_id.set(None);
    });

    let on_open_admin = Callback::new(move |_| {
        push_url_path("/admin");
        set_is_admin_view.set(true);
        set_selected_paper_id.set(None);
    });

    let on_back_from_admin = Callback::new(move |_| {
        push_url_path("/");
        set_is_admin_view.set(false);
    });

    view! {
        <CommandPalette
            is_open=palette_open
            set_is_open=set_palette_open
            universities=universities
            papers=all_loaded_papers
            on_select_univ=on_select_univ
            on_open_paper=on_view_paper
        />

        {move || {
            if is_admin_view.get() {
                return view! {
                    <AdminPanel
                        universities=universities
                        papers=all_loaded_papers
                        on_refresh=Callback::new(move |_| set_refresh_tick.update(|t| *t += 1))
                        on_back_home=on_back_from_admin
                    />
                }.into_view();
            }

            match selected_paper_id.get() {
                Some(paper_id) => view! {
                    <PaperViewer
                        paper_id=paper_id
                        detail_resource=detail_resource
                        on_back=on_back
                    />
                }.into_view(),
                None => view! {
                    <div class="min-h-screen flex flex-col bg-[#0B192C]">
                        <Navbar
                            universities=universities
                            active_univ=active_univ
                            on_select_univ=on_select_univ
                            search_query=search_query
                            set_search_query=set_search_query
                            active_nav=active_nav
                            set_active_nav=set_active_nav
                            on_open_palette=Callback::new(move |_| set_palette_open.set(true))
                            on_open_admin=on_open_admin
                        />

                        <main class="flex-1 px-4 py-6 sm:px-7">
                            <div class="mx-auto grid max-w-[1380px] grid-cols-1 lg:grid-cols-[260px_1fr] rounded-xl shadow-[0_28px_65px_rgba(2,8,20,0.68)]">
                                <Sidebar
                                    available_branches=available_branches
                                    available_semesters=available_semesters
                                    selected_branch=selected_branch
                                    set_selected_branch=set_selected_branch
                                    selected_semester=selected_semester
                                    set_selected_semester=set_selected_semester
                                    on_reset=on_reset
                                />
                                <NotebookBody
                                    universities=universities
                                    active_nav=active_nav
                                    search_query=search_query
                                    papers=visible_papers
                                    is_loading=is_loading
                                    on_view_paper=on_view_paper
                                    on_select_univ=on_select_univ
                                    on_open_admin=on_open_admin
                                />
                            </div>
                        </main>
                    </div>
                }.into_view(),
            }
        }}
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <App /> });
}
