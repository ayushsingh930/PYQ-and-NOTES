use leptos::*;

use crate::data::{university_by_slug, ApiPaper, API_BASE, UNIVERSITIES};
use crate::search::highlight_segments;

#[component]
fn HighlightedText(text: String, query: ReadSignal<String>) -> impl IntoView {
    view! {
        <span>
            {move || {
                let q = query.get();
                highlight_segments(&text, &q)
                    .into_iter()
                    .map(|(seg, is_match)| {
                        if is_match {
                            view! {
                                <mark class="rounded bg-amber-200/90 px-0.5 text-slate-900">{seg}</mark>
                            }
                            .into_view()
                        } else {
                            view! { <span>{seg}</span> }.into_view()
                        }
                    })
                    .collect_view()
            }}
        </span>
    }
}

#[component]
pub fn NotebookBody(
    active_univ: ReadSignal<String>,
    active_nav: ReadSignal<&'static str>,
    search_query: ReadSignal<String>,
    papers: Signal<Vec<ApiPaper>>,
    is_loading: Signal<bool>,
    api_error: Signal<Option<String>>,
    saved_ids: ReadSignal<Vec<i64>>,
    on_toggle_save: Callback<i64>,
    on_view_paper: Callback<i64>,
    on_select_univ: Callback<&'static str>,
) -> impl IntoView {
    view! {
        <section class="ruled-notebook-paper relative flex flex-1 flex-col rounded-b-xl lg:rounded-r-xl lg:rounded-bl-none pl-14 pr-8 py-6">
            // Vertical Red Margin Line on the left
            <div
                class="pointer-events-none absolute inset-y-0 left-10 w-1 border-l border-red-600/30 border-r border-red-600/15"
                aria-hidden="true"
            ></div>

            // Notebook Header Strip
            <div class="mb-4 flex flex-wrap items-end justify-between gap-4 border-b-2 border-blue-700/25 pb-3">
                <div>
                    <p class="font-mono text-[11px] font-medium uppercase tracking-wider text-slate-500">
                        {move || {
                            let u = university_by_slug(&active_univ.get());
                            format!("{} ({}) · Rust WASM Instant Archive", u.short_name, u.location)
                        }}
                    </p>
                    <h1 class="text-xl font-bold tracking-tight text-slate-900">
                        {move || {
                            if active_nav.get() == "Universities" {
                                "All-India Technical Universities".to_string()
                            } else {
                                "Previous Year Question Papers".to_string()
                            }
                        }}
                    </h1>
                </div>
                <div class="flex items-center gap-2 font-mono text-xs">
                    {move || {
                        if is_loading.get() {
                            view! {
                                <span class="inline-flex items-center gap-1.5 rounded-md border border-blue-200 bg-blue-50 px-2.5 py-1 text-[11px] font-semibold text-blue-700">
                                    <span class="h-2 w-2 animate-ping rounded-full bg-blue-600"></span>
                                    "Syncing..."
                                </span>
                            }
                            .into_view()
                        } else {
                            ().into_view()
                        }
                    }}
                    <span class="rounded-md border border-slate-300 bg-white/90 px-2.5 py-1 font-semibold text-[#0B192C]">
                        {move || format!("{} Papers", papers.get().len())}
                    </span>
                </div>
            </div>

            // All-India Universities Directory View (when "Universities" tab is active)
            {move || {
                if active_nav.get() == "Universities" {
                    return view! {
                        <div class="grid grid-cols-1 md:grid-cols-2 gap-4 mt-2">
                            {UNIVERSITIES
                                .into_iter()
                                .map(|u| {
                                    let is_selected = move || active_univ.get() == u.slug;
                                    view! {
                                        <article class="gpu-card flex flex-col justify-between gap-3 rounded-xl border border-slate-300/85 border-l-4 border-l-[#0B192C] bg-white/90 p-4 shadow-sm">
                                            <div class="flex items-start justify-between gap-2">
                                                <div>
                                                    <h3 class="text-sm font-bold text-slate-900">{u.short_name}</h3>
                                                    <p class="text-xs text-slate-600">{u.full_name}</p>
                                                    <p class="mt-1 font-mono text-[11px] text-slate-500">{u.location}</p>
                                                </div>
                                                {if u.is_live {
                                                    view! {
                                                        <span class="rounded-full border border-emerald-300 bg-emerald-50 px-2.5 py-0.5 font-mono text-[10px] font-bold text-emerald-700">
                                                            "LIVE"
                                                        </span>
                                                    }.into_view()
                                                } else {
                                                    view! {
                                                        <span class="rounded-full border border-amber-300 bg-amber-50 px-2.5 py-0.5 font-mono text-[10px] font-bold text-amber-800">
                                                            "COMING SOON"
                                                        </span>
                                                    }.into_view()
                                                }}
                                            </div>
                                            <button
                                                type="button"
                                                class=move || {
                                                    if is_selected() {
                                                        "gpu-press self-start rounded-md bg-blue-700 px-3 py-1.5 font-mono text-xs font-semibold text-white"
                                                    } else {
                                                        "gpu-press self-start rounded-md bg-[#0B192C] px-3 py-1.5 font-mono text-xs font-semibold text-white hover:bg-[#162f52]"
                                                    }
                                                }
                                                on:click=move |_| on_select_univ.call(u.slug)
                                            >
                                                {format!("Open /univ/{}", u.slug)}
                                            </button>
                                        </article>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                    .into_view();
                }
                ().into_view()
            }}

            // Papers Table View (when not on Universities directory)
            {move || {
                if active_nav.get() == "Universities" {
                    return ().into_view();
                }

                let univ = university_by_slug(&active_univ.get());
                if !univ.is_live {
                    return view! {
                        <div class="mt-4 rounded-xl border border-dashed border-amber-400/70 bg-white/85 p-8 text-center">
                            <span class="rounded-full border border-amber-300 bg-amber-50 px-3 py-1 font-mono text-[11px] font-bold text-amber-800">
                                "COMING SOON · READY TO SCALE"
                            </span>
                            <h2 class="mt-3 text-lg font-bold text-slate-900">
                                {format!("{} ({}) Archive", univ.short_name, univ.location)}
                            </h2>
                            <p class="mt-1 text-xs text-slate-600">
                                "Schema & routing (/univ/" {univ.slug} ") are live. Question papers for this university are currently being digitized."
                            </p>
                            <button
                                type="button"
                                class="gpu-press mt-4 rounded-md bg-[#0B192C] px-4 py-2 text-xs font-semibold text-white hover:bg-[#162f52]"
                                on:click=move |_| on_select_univ.call("rgpv")
                            >
                                "Switch to RGPV Bhopal (Live)"
                            </button>
                        </div>
                    }
                    .into_view();
                }

                view! {
                    <div>
                        {move || {
                            api_error.get().map(|err| {
                                view! {
                                    <div class="mb-3 rounded-lg border border-amber-300 bg-amber-50/90 px-4 py-2.5 text-xs text-amber-900">
                                        <strong>"Backend Offline: "</strong>
                                        {err}
                                        " — Start the Axum server with "
                                        <code class="rounded bg-amber-100 px-1 font-mono">"cargo run"</code>
                                        " inside "
                                        <code class="rounded bg-amber-100 px-1 font-mono">"backend/"</code>
                                        "."
                                    </div>
                                }
                            })
                        }}

                        <div class="hidden md:grid md:grid-cols-[1.45fr_1fr_1.2fr] items-center border-b border-blue-600/20 px-4 pb-2 font-mono text-[10.5px] font-semibold tracking-widest text-slate-500">
                            <span>"SUBJECT & SESSION"</span>
                            <span>"BADGES"</span>
                            <span class="text-right">"ACTIONS"</span>
                        </div>

                        <div class="mt-3 flex flex-col gap-3">
                            {move || {
                                let list = papers.get();
                                if is_loading.get() && list.is_empty() {
                                    view! {
                                        <div class="space-y-3">
                                            <div class="h-20 animate-pulse rounded-lg border border-slate-200 bg-white/70"></div>
                                            <div class="h-20 animate-pulse rounded-lg border border-slate-200 bg-white/70"></div>
                                        </div>
                                    }
                                    .into_view()
                                } else if list.is_empty() {
                                    view! {
                                        <div class="rounded-lg border border-dashed border-slate-300 bg-white/75 p-8 text-center">
                                            <p class="text-sm font-semibold text-slate-800">"No matching RGPV papers found."</p>
                                            <p class="mt-1 text-xs text-slate-500">"Try clearing your search or pressing Ctrl+K to jump anywhere."</p>
                                        </div>
                                    }
                                    .into_view()
                                } else {
                                    list.into_iter()
                                        .map(|paper| {
                                            let paper_id = paper.id;
                                            let download_url = format!("{API_BASE}/api/papers/{paper_id}/file?download=true");
                                            let is_saved = move || saved_ids.get().contains(&paper_id);
                                            let title_str = format!("{}: {} ({})", paper.code, paper.subject, paper.session);

                                            view! {
                                                <article class="gpu-card grid grid-cols-1 md:grid-cols-[1.45fr_1fr_1.2fr] items-center gap-3 rounded-lg border border-slate-300/85 border-l-4 border-l-[#0B192C] bg-white/90 px-4 py-3.5 shadow-sm hover:border-blue-500/50 hover:border-l-blue-700 hover:shadow-md">
                                                    <div>
                                                        <div class="flex items-center gap-2">
                                                            <h3 class="text-sm font-semibold text-slate-900">
                                                                <HighlightedText text=title_str query=search_query />
                                                            </h3>
                                                            <button
                                                                type="button"
                                                                title="Bookmark paper"
                                                                class=move || {
                                                                    if is_saved() {
                                                                        "gpu-press text-amber-500"
                                                                    } else {
                                                                        "gpu-press text-slate-400 hover:text-blue-600"
                                                                    }
                                                                }
                                                                on:click=move |_| on_toggle_save.call(paper_id)
                                                            >
                                                                <svg width="14" height="14" viewBox="0 0 24 24" fill=move || if is_saved() { "currentColor" } else { "none" } stroke="currentColor" stroke-width="2">
                                                                    <path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z" />
                                                                </svg>
                                                            </button>
                                                        </div>
                                                        <p class="mt-0.5 font-mono text-[11px] text-slate-500">
                                                            {format!("{} · {} Marks · Solution: {}", paper.exam_type, paper.marks, paper.solution_status)}
                                                        </p>
                                                    </div>

                                                    <div class="flex flex-wrap gap-1.5">
                                                        <span class="rounded border border-blue-200 bg-blue-50 px-2 py-0.5 font-mono text-[11px] font-medium text-blue-800">
                                                            {paper.semester_label.clone()}
                                                        </span>
                                                        <span class="rounded border border-slate-300 bg-slate-100 px-2 py-0.5 font-mono text-[11px] font-medium text-slate-800">
                                                            {paper.branch_code.clone()}
                                                        </span>
                                                        <span class="rounded border border-red-200 bg-red-50 px-2 py-0.5 font-mono text-[11px] font-medium text-red-800">
                                                            {paper.university_badge.clone()}
                                                        </span>
                                                    </div>

                                                    <div class="flex flex-wrap items-center md:justify-end gap-2">
                                                        <a
                                                            href=download_url
                                                            download
                                                            class="gpu-press inline-flex items-center rounded-md bg-[#0B192C] px-3 py-1.5 text-xs font-semibold text-white hover:bg-[#162f52]"
                                                        >
                                                            "Download PDF"
                                                        </a>
                                                        <button
                                                            type="button"
                                                            class="gpu-press rounded-md border border-slate-300 bg-white px-3 py-1.5 text-xs font-semibold text-slate-800 hover:bg-slate-50"
                                                            on:click=move |_| on_view_paper.call(paper_id)
                                                        >
                                                            "View Paper"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="gpu-press rounded-md border border-blue-200 bg-white px-3 py-1.5 text-xs font-semibold text-blue-700 hover:bg-blue-50"
                                                            on:click=move |_| on_view_paper.call(paper_id)
                                                        >
                                                            "View Solution"
                                                        </button>
                                                    </div>
                                                </article>
                                            }
                                        })
                                        .collect_view()
                                }
                            }}
                        </div>
                    </div>
                }
                .into_view()
            }}
        </section>
    }
}
