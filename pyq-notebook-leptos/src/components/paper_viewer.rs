use leptos::*;

use crate::data::{ApiPaperDetail, API_BASE};

#[component]
pub fn PaperViewer(
    paper_id: i64,
    detail_resource: Resource<Option<i64>, Option<Result<ApiPaperDetail, String>>>,
    on_back: Callback<()>,
) -> impl IntoView {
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
                <div class="mx-auto flex max-w-[1320px] flex-wrap items-center justify-between gap-3 px-5 py-2.5">
                    // Left: Back Button + Paper Title
                    <div class="flex items-center gap-3">
                        <button
                            type="button"
                            class="gpu-press inline-flex items-center gap-1.5 rounded-lg border border-slate-400/25 bg-white/10 px-3 py-1.5 text-xs font-medium text-white hover:bg-white/15"
                            on:click=move |_| on_back.call(())
                        >
                            <span>"← Back"</span>
                        </button>
                        <div class="font-mono text-xs text-slate-200">
                            {move || match detail_resource.get() {
                                Some(Some(Ok(d))) => format!("{}: {} ({}) · {}", d.code, d.subject, d.session, d.semester_label),
                                _ => format!("Question Paper #{paper_id}"),
                            }}
                        </div>
                    </div>

                    // Center: Page Jump & Zoom +/-
                    <div class="flex items-center gap-2 font-mono text-xs text-slate-200">
                        <button
                            type="button"
                            class="gpu-press rounded border border-slate-400/30 bg-white/10 px-2.5 py-1 hover:bg-white/20"
                            on:click=move |_| set_page_num.update(|p| *p = (*p).saturating_sub(1).max(1))
                        >
                            "‹ Prev"
                        </button>
                        <span class="px-1 font-semibold">
                            {move || format!("Page {} / {total_pages}", page_num.get())}
                        </span>
                        <button
                            type="button"
                            class="gpu-press rounded border border-slate-400/30 bg-white/10 px-2.5 py-1 hover:bg-white/20"
                            on:click=move |_| set_page_num.update(|p| *p = (*p + 1).min(total_pages))
                        >
                            "Next ›"
                        </button>
                        <span class="mx-1 text-slate-500">"|"</span>
                        <button
                            type="button"
                            class="gpu-press rounded border border-slate-400/30 bg-white/10 px-2.5 py-1 hover:bg-white/20"
                            on:click=move |_| set_zoom_pct.update(|z| *z = (*z).saturating_sub(10).max(75))
                        >
                            "−"
                        </button>
                        <span class="w-11 text-center font-semibold">
                            {move || format!("{}%", zoom_pct.get())}
                        </span>
                        <button
                            type="button"
                            class="gpu-press rounded border border-slate-400/30 bg-white/10 px-2.5 py-1 hover:bg-white/20"
                            on:click=move |_| set_zoom_pct.update(|z| *z = (*z + 10).min(150))
                        >
                            "+"
                        </button>
                    </div>

                    // Right: Download Paper, Print, Night Mode
                    <div class="flex items-center gap-2">
                        <a
                            href=download_pdf_url
                            download
                            class="gpu-press inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-blue-500"
                        >
                            <span>"Download Paper"</span>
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

            // Single-Page Full-Width PDF Viewer on Ruled Notebook Canvas
            <main class="flex-1 px-4 py-6 sm:px-6">
                <section class=move || {
                    if night_mode.get() {
                        "relative mx-auto flex max-w-[1160px] min-h-[calc(100vh-120px)] flex-col rounded-xl border border-slate-700 bg-[#131D2D] p-6 pl-14 shadow-[0_30px_70px_rgba(2,6,18,0.7)]"
                    } else {
                        "ruled-notebook-paper relative mx-auto flex max-w-[1160px] min-h-[calc(100vh-120px)] flex-col rounded-xl border border-[#ddd8ca] p-6 pl-14 shadow-[0_30px_70px_rgba(2,6,18,0.7)]"
                    }
                }>
                    <div
                        class="pointer-events-none absolute inset-y-0 left-10 w-1 border-l border-red-600/30 border-r border-red-600/15"
                        aria-hidden="true"
                    ></div>

                    <div class="mb-3 flex flex-wrap items-center justify-between gap-2 border-b border-blue-600/20 pb-2.5">
                        <span class="font-mono text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                            "RGPV QUESTION PAPER · FULL-WIDTH IN-APP PDF VIEWER"
                        </span>
                        <span class="font-mono text-[11px] text-slate-500">
                            {move || match detail_resource.get() {
                                Some(Some(Ok(d))) => format!("{} · {} Marks", d.exam_type, d.marks),
                                _ => String::new(),
                            }}
                        </span>
                    </div>

                    <div class="flex-1 overflow-auto rounded-lg border border-slate-300/75 bg-white shadow-inner">
                        <div style=zoom_style class="min-h-[700px] w-full">
                            <iframe
                                src=inline_pdf_url
                                loading="lazy"
                                title="RGPV Question Paper PDF"
                                class="h-[740px] w-full border-0"
                            ></iframe>
                        </div>
                    </div>
                </section>
            </main>
        </div>
    }
}
