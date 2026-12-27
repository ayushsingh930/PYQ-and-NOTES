use leptos::*;

use crate::data::{ApiPaper, UniversityDto, API_BASE};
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
                            view! { <mark class="rounded bg-amber-200/90 px-0.5 text-slate-900">{seg}</mark> }.into_view()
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
    universities: Signal<Vec<UniversityDto>>,
    active_nav: ReadSignal<&'static str>,
    search_query: ReadSignal<String>,
    papers: Signal<Vec<ApiPaper>>,
    is_loading: Signal<bool>,
    on_view_paper: Callback<i64>,
    on_select_univ: Callback<Option<String>>,
    on_open_admin: Callback<()>,
) -> impl IntoView {
    view! {
        <section class="ruled-notebook-paper relative flex flex-1 flex-col rounded-b-xl lg:rounded-r-xl lg:rounded-bl-none pl-14 pr-8 py-6">
            <div
                class="pointer-events-none absolute inset-y-0 left-10 w-1 border-l border-red-600/25 border-r border-red-600/10"
                aria-hidden="true"
            ></div>

            <div class="mb-4 flex flex-wrap items-end justify-between gap-4 border-b border-blue-700/20 pb-3">
                <div>
                    <p class="font-mono text-[11px] font-medium uppercase tracking-wider text-slate-500">
                        "PYQ NOTEBOOK · QUESTION PAPER ARCHIVE"
                    </p>
                    <h1 class="text-xl font-bold tracking-tight text-slate-900">
                        {move || {
                            if active_nav.get() == "Universities" {
                                "Universities".to_string()
                            } else {
                                "Question Papers".to_string()
                            }
                        }}
                    </h1>
                </div>
                <div class="flex items-center gap-2 font-mono text-xs">
                    {move || {
                        if is_loading.get() {
                            view! {
                                <span class="inline-flex items-center gap-1.5 rounded-md border border-blue-200 bg-blue-50 px-2.5 py-1 text-[11px] font-semibold text-blue-700">
                                    "Loading..."
                                </span>
                            }.into_view()
                        } else {
                            ().into_view()
                        }
                    }}
                    <span class="rounded-md border border-slate-300 bg-white/90 px-2.5 py-1 font-semibold text-[#0B192C]">
                        {move || format!("{} Papers", papers.get().len())}
                    </span>
                </div>
            </div>

            {move || {
                if active_nav.get() == "Universities" {
                    let list = universities.get();
                    if list.is_empty() {
                        return view! {
                            <div class="mt-4 rounded-xl border border-dashed border-slate-300 bg-white/85 p-10 text-center">
                                <p class="text-sm font-semibold text-slate-800">"No universities added yet. Upload from Admin Panel."</p>
                                <button
                                    type="button"
                                    class="gpu-press mt-4 rounded-md bg-[#0B192C] px-4 py-2 text-xs font-semibold text-white hover:bg-[#162f52]"
                                    on:click=move |_| on_open_admin.call(())
                                >
                                    "Open Admin Panel"
                                </button>
                            </div>
                        }.into_view();
                    }
                    return view! {
                        <div class="grid grid-cols-1 md:grid-cols-2 gap-4 mt-2">
                            {list.into_iter().map(|u| {
                                let slug = u.slug.clone();
                                view! {
                                    <article class="gpu-card flex flex-col justify-between gap-3 rounded-xl border border-slate-900/10 border-l-[3px] border-l-[#0B192C] bg-white/90 p-4 shadow-sm">
                                        <div>
                                            <h3 class="text-sm font-bold text-slate-900">{u.name}</h3>
                                            <p class="mt-1 font-mono text-[11px] text-slate-500">{format!("{}, {}", u.city, u.state)}</p>
                                        </div>
                                        <button
                                            type="button"
                                            class="gpu-press self-start rounded-md bg-[#0B192C] px-3 py-1.5 font-mono text-xs font-semibold text-white hover:bg-[#162f52]"
                                            on:click=move |_| on_select_univ.call(Some(slug.clone()))
                                        >
                                            {format!("View /univ/{}", u.slug)}
                                        </button>
                                    </article>
                                }
                            }).collect_view()}
                        </div>
                    }.into_view();
                }

                let list = papers.get();
                if list.is_empty() {
                    return view! {
                        <div class="mt-4 rounded-xl border border-dashed border-slate-300 bg-white/85 p-10 text-center">
                            <p class="text-sm font-semibold text-slate-800">"No papers uploaded yet. Upload from Admin Panel."</p>
                            <button
                                type="button"
                                class="gpu-press mt-4 rounded-md bg-[#0B192C] px-4 py-2 text-xs font-semibold text-white hover:bg-[#162f52]"
                                on:click=move |_| on_open_admin.call(())
                            >
                                "Go to Admin Panel"
                            </button>
                        </div>
                    }.into_view();
                }

                view! {
                    <div class="mt-2 flex flex-col gap-3">
                        {list.into_iter().map(|paper| {
                            let paper_id = paper.id;
                            let download_url = format!("{API_BASE}/api/papers/{paper_id}/file?download=true");
                            view! {
                                <article class="gpu-card grid grid-cols-1 md:grid-cols-[1.55fr_0.9fr_1.15fr] items-center gap-4 rounded-lg border border-slate-900/10 border-l-[3px] border-l-[#0B192C] bg-white/90 px-4 py-3 shadow-sm hover:border-blue-500/35 hover:border-l-blue-700 hover:shadow-md">
                                    <div>
                                        <div class="flex flex-wrap items-center gap-2">
                                            <span class="rounded border border-blue-200 bg-blue-50 px-1.5 py-0.5 font-mono text-[11px] font-bold tabular-nums text-[#0B192C]">
                                                {paper.code.clone()}
                                            </span>
                                            <h3 class="text-sm font-semibold leading-snug tracking-tight text-slate-900">
                                                <HighlightedText text=paper.subject.clone() query=search_query />
                                            </h3>
                                        </div>
                                        <p class="mt-1 font-mono text-[11px] tabular-nums text-slate-500">
                                            {format!("{} · {} · {} Marks", paper.year, paper.exam_type, paper.marks)}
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
                                        <button
                                            type="button"
                                            class="gpu-press min-h-[34px] rounded-md bg-[#0B192C] px-3 py-1.5 text-xs font-semibold text-white hover:bg-[#162f52]"
                                            on:click=move |_| on_view_paper.call(paper_id)
                                        >
                                            "View Paper"
                                        </button>
                                        <a
                                            href=download_url
                                            download
                                            class="gpu-press inline-flex min-h-[34px] items-center rounded-md border border-slate-900/20 bg-transparent px-3 py-1.5 text-xs font-semibold text-[#0B192C] hover:bg-slate-100"
                                        >
                                            "Download Paper"
                                        </a>
                                    </div>
                                </article>
                            }
                        }).collect_view()}
                    </div>
                }.into_view()
            }}
        </section>
    }
}
