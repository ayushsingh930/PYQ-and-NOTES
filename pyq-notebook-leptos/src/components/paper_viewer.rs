use leptos::*;

use crate::data::{ApiPaperDetail, API_BASE};

#[component]
pub fn PaperViewer(
    paper_id: i64,
    detail_resource: Resource<Option<i64>, Option<Result<ApiPaperDetail, String>>>,
    on_back: Callback<()>,
) -> impl IntoView {
    let (active_q, set_active_q) = create_signal(1_u8);
    let (zoom_pct, set_zoom_pct) = create_signal(100_u16);
    let (page_num, set_page_num) = create_signal(1_u8);
    let (night_mode, set_night_mode) = create_signal(false);

    let total_pages = 4_u8;
    let inline_pdf_url = move || format!("{API_BASE}/api/papers/{paper_id}/file#page={}", page_num.get());
    let download_pdf_url = format!("{API_BASE}/api/papers/{paper_id}/file?download=true");

    let zoom_style = move || {
        let scale = f32::from(zoom_pct.get()) / 100.0;
        format!(
            "transform: translate3d(0, 0, 0) scale({scale}); transform-origin: top center; transition: transform 280ms cubic-bezier(0.16, 1, 0.3, 1);"
        )
    };

    view! {
        <div class=move || {
            if night_mode.get() {
                "min-h-screen flex flex-col bg-[#070F1C] text-slate-100 transition-colors duration-300"
            } else {
                "min-h-screen flex flex-col bg-[#0B192C] text-slate-900 transition-colors duration-300"
            }
        }>
            // Top Deep Navy Toolbar (#0B192C)
            <header class="sticky top-0 z-40 border-b border-slate-400/20 bg-[#0B192C]/95 backdrop-blur-md shadow-lg">
                <div class="mx-auto flex max-w-[1440px] flex-wrap items-center justify-between gap-3 px-5 py-2.5">
                    // Left: Back Button + Paper Title
                    <div class="flex items-center gap-3">
                        <button
                            type="button"
                            class="gpu-press inline-flex items-center gap-1.5 rounded-lg border border-slate-400/25 bg-white/10 px-3 py-1.5 text-xs font-medium text-white hover:bg-white/15"
                            on:click=move |_| on_back.call(())
                        >
                            <span>"← Back"</span>
                        </button>
                        <div class="hidden sm:block font-mono text-xs text-slate-300">
                            {move || match detail_resource.get() {
                                Some(Some(Ok(d))) => format!("{}: {} ({})", d.code, d.subject, d.session),
                                _ => format!("Paper #{paper_id}"),
                            }}
                        </div>
                    </div>

                    // Center: Question Jump Tabs (Q1 - Q8)
                    <div class="flex items-center gap-1 overflow-x-auto" role="tablist" aria-label="Question Jump Tabs">
                        {(1_u8..=8_u8)
                            .map(|q| {
                                let is_active = move || active_q.get() == q;
                                view! {
                                    <button
                                        type="button"
                                        class=move || {
                                            if is_active() {
                                                "gpu-press rounded-md bg-blue-600 px-2.5 py-1 font-mono text-[11px] font-bold text-white shadow-sm"
                                            } else {
                                                "gpu-press rounded-md bg-white/5 px-2.5 py-1 font-mono text-[11px] font-medium text-slate-300 hover:bg-white/15 hover:text-white"
                                            }
                                        }
                                        on:click=move |_| set_active_q.set(q)
                                    >
                                        {format!("Q{q}")}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>

                    // Right: Download PDF, Print, Toggle Night Mode
                    <div class="flex items-center gap-2">
                        <a
                            href=download_pdf_url
                            download
                            class="gpu-press inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-blue-500"
                        >
                            <span>"Download PDF"</span>
                        </a>
                        <button
                            type="button"
                            class="gpu-press rounded-lg border border-slate-400/25 bg-white/5 px-3 py-1.5 text-xs font-medium text-slate-100 hover:bg-white/15"
                            on:click=move |_| {
                                let _ = window().print();
                            }
                        >
                            "Print"
                        </button>
                        <button
                            type="button"
                            class=move || {
                                if night_mode.get() {
                                    "gpu-press rounded-lg border border-blue-400/50 bg-blue-600/30 px-3 py-1.5 text-xs font-semibold text-blue-200"
                                } else {
                                    "gpu-press rounded-lg border border-slate-400/25 bg-white/5 px-3 py-1.5 text-xs font-medium text-slate-100 hover:bg-white/15"
                                }
                            }
                            on:click=move |_| set_night_mode.update(|n| *n = !*n)
                        >
                            {move || if night_mode.get() { "Daylight" } else { "Night Mode" }}
                        </button>
                    </div>
                </div>
            </header>

            // Split-Screen Dual-Page Ruled Notebook
            <main class="flex-1 px-4 py-5 sm:px-6">
                <div class="mx-auto grid max-w-[1440px] min-h-[calc(100vh-108px)] grid-cols-1 lg:grid-cols-2 rounded-xl shadow-[0_30px_70px_rgba(2,6,18,0.7)] overflow-hidden">
                    // LEFT PAGE: Embedded In-App PDF / Question Paper Viewer
                    <section class=move || {
                        if night_mode.get() {
                            "relative flex flex-col border-b lg:border-b-0 lg:border-r border-slate-700 bg-[#131D2D] p-5"
                        } else {
                            "ruled-notebook-paper relative flex flex-col border-b lg:border-b-0 lg:border-r border-[#ddd8ca] p-5 pl-12"
                        }
                    }>
                        <div
                            class="pointer-events-none absolute inset-y-0 left-9 w-1 border-l border-red-600/30"
                            aria-hidden="true"
                        ></div>

                        // PDF Controls Bar (Zoom +/- and Page Indicator)
                        <div class="mb-3 flex flex-wrap items-center justify-between gap-2 border-b border-blue-600/20 pb-2.5">
                            <span class="font-mono text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                                "LEFT PAGE · QUESTION PAPER PDF"
                            </span>
                            <div class="flex items-center gap-2 font-mono text-xs">
                                <button
                                    type="button"
                                    class="gpu-press rounded border border-slate-300 bg-white/80 px-2 py-0.5 text-slate-800 hover:bg-slate-100"
                                    on:click=move |_| set_page_num.update(|p| *p = (*p).saturating_sub(1).max(1))
                                >
                                    "‹"
                                </button>
                                <span class="text-[11px] font-semibold">
                                    {move || format!("Page {} / {total_pages}", page_num.get())}
                                </span>
                                <button
                                    type="button"
                                    class="gpu-press rounded border border-slate-300 bg-white/80 px-2 py-0.5 text-slate-800 hover:bg-slate-100"
                                    on:click=move |_| set_page_num.update(|p| *p = (*p + 1).min(total_pages))
                                >
                                    "›"
                                </button>
                                <span class="mx-1 text-slate-400">"|"</span>
                                <button
                                    type="button"
                                    class="gpu-press rounded border border-slate-300 bg-white/80 px-2 py-0.5 text-slate-800 hover:bg-slate-100"
                                    on:click=move |_| set_zoom_pct.update(|z| *z = (*z).saturating_sub(10).max(75))
                                >
                                    "−"
                                </button>
                                <span class="w-11 text-center text-[11px] font-semibold">
                                    {move || format!("{}%", zoom_pct.get())}
                                </span>
                                <button
                                    type="button"
                                    class="gpu-press rounded border border-slate-300 bg-white/80 px-2 py-0.5 text-slate-800 hover:bg-slate-100"
                                    on:click=move |_| set_zoom_pct.update(|z| *z = (*z + 10).min(150))
                                >
                                    "+"
                                </button>
                            </div>
                        </div>

                        // Smooth Lazy-Loaded In-App PDF Frame
                        <div class="flex-1 overflow-auto rounded-lg border border-slate-300/70 bg-white/80 shadow-inner">
                            <div style=zoom_style class="h-full min-h-[560px] w-full">
                                <iframe
                                    src=inline_pdf_url
                                    loading="lazy"
                                    title="RGPV Question Paper PDF Viewer"
                                    class="h-[600px] w-full border-0"
                                ></iframe>
                            </div>
                        </div>
                    </section>

                    // RIGHT PAGE: Verified Step-by-Step Solution & Notes on Ruled Paper
                    <section class=move || {
                        if night_mode.get() {
                            "relative flex flex-col bg-[#162235] p-6 pl-14 text-slate-100 transition-colors duration-300"
                        } else {
                            "ruled-notebook-paper relative flex flex-col p-6 pl-14 text-slate-900 transition-colors duration-300"
                        }
                    }>
                        <div
                            class="pointer-events-none absolute inset-y-0 left-10 w-1 border-l border-red-600/30 border-r border-red-600/15"
                            aria-hidden="true"
                        ></div>

                        <div class="mb-4 flex items-center justify-between border-b border-blue-600/20 pb-2.5">
                            <span class="font-mono text-[11px] font-semibold uppercase tracking-wider text-red-700">
                                "RIGHT PAGE · VERIFIED STEP-BY-STEP SOLUTION"
                            </span>
                            <span class="rounded-full border border-emerald-300 bg-emerald-50 px-2.5 py-0.5 font-mono text-[10.5px] font-semibold text-emerald-800">
                                "✓ IIT / RGPV Verified"
                            </span>
                        </div>

                        {move || match detail_resource.get() {
                            Some(Some(Ok(detail))) => {
                                let q = active_q.get();
                                view! {
                                    <div class="gpu-card flex flex-col gap-4">
                                        <div>
                                            <p class="font-mono text-xs text-blue-600 font-semibold">
                                                {format!("{} · {} · {}", detail.code, detail.semester_label, detail.exam_type)}
                                            </p>
                                            <h2 class="mt-1 text-lg font-bold">
                                                {format!("Question {q} — Step-by-Step Solution & Notes")}
                                            </h2>
                                        </div>

                                        <div class="rounded-lg border border-slate-300/70 bg-white/80 p-4 text-sm leading-7 text-slate-800 shadow-sm">
                                            <p class="font-mono text-[11px] font-bold uppercase tracking-wider text-blue-700 mb-1">
                                                {format!("STEP 1 · CORE DERIVATION (Q{q})")}
                                            </p>
                                            <p>{detail.solution_preview.clone()}</p>
                                        </div>

                                        <div class="rounded-lg border border-blue-200 bg-blue-50/80 p-4 font-mono text-xs leading-6 text-blue-950">
                                            <p class="font-bold mb-1">"EXAMINER NOTES & MARKING SCHEME"</p>
                                            <p>{format!("Total Marks: {} | Solution Status: {} | Branch: {}", detail.marks, detail.solution_status, detail.branch_name)}</p>
                                        </div>
                                    </div>
                                }
                                .into_view()
                            }
                            Some(Some(Err(err))) => view! {
                                <div class="rounded-lg border border-red-300 bg-red-50 p-4 text-xs text-red-800">{err}</div>
                            }.into_view(),
                            _ => view! {
                                <div class="space-y-3">
                                    <div class="h-6 w-2/3 animate-pulse rounded bg-slate-200/70"></div>
                                    <div class="h-28 animate-pulse rounded-lg bg-white/60"></div>
                                </div>
                            }.into_view(),
                        }}
                    </section>
                </div>
            </main>
        </div>
    }
}
