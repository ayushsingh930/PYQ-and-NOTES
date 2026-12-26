use leptos::*;

use crate::data::{university_by_slug, NAV_LINKS, UNIVERSITIES};

#[component]
pub fn Navbar(
    active_univ: ReadSignal<String>,
    on_select_univ: Callback<&'static str>,
    search_query: ReadSignal<String>,
    set_search_query: WriteSignal<String>,
    active_nav: ReadSignal<&'static str>,
    set_active_nav: WriteSignal<&'static str>,
    saved_count: Signal<usize>,
    on_open_palette: Callback<()>,
    on_open_admin: Callback<()>,
) -> impl IntoView {
    view! {
        <header class="sticky top-0 z-40 border-b border-slate-400/20 bg-[#0B192C]/95 backdrop-blur-md shadow-lg">
            <div class="mx-auto flex max-w-[1380px] flex-wrap items-center justify-between gap-4 px-6 py-3">
                // Logo & Dynamic University Switcher
                <div class="flex items-center gap-3">
                    <div class="flex h-10 w-10 items-center justify-center rounded-xl border border-blue-400/30 bg-[#122645] shadow-inner">
                        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="#93C5FD" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                            <path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H20v20H6.5a2.5 2.5 0 0 1 0-5H20" />
                            <path d="M8 7h8" />
                            <path d="M8 11h6" />
                        </svg>
                    </div>
                    <div>
                        <div class="flex items-center gap-2">
                            <span class="text-sm font-bold tracking-wider text-slate-50">"PYQ NOTEBOOK"</span>
                            <span class="rounded border border-blue-400/30 bg-blue-500/15 px-1.5 py-0.5 font-mono text-[10px] font-semibold text-blue-300">
                                {move || university_by_slug(&active_univ.get()).slug.to_uppercase()}
                            </span>
                        </div>
                        // Clean University Switcher Dropdown
                        <select
                            aria-label="Switch University"
                            class="mt-0.5 cursor-pointer bg-transparent text-xs font-medium text-slate-300 outline-none hover:text-white"
                            on:change=move |ev| {
                                let val = event_target_value(&ev);
                                if let Some(u) = UNIVERSITIES.iter().find(|u| u.slug == val) {
                                    on_select_univ.call(u.slug);
                                }
                            }
                        >
                            {UNIVERSITIES
                                .into_iter()
                                .map(|u| {
                                    let selected = move || active_univ.get() == u.slug;
                                    let label = if u.is_live {
                                        format!("{} (Live)", u.short_name)
                                    } else {
                                        format!("{} (Coming Soon)", u.short_name)
                                    };
                                    view! {
                                        <option value=u.slug selected=selected class="bg-[#0B192C] text-slate-100">
                                            {label}
                                        </option>
                                    }
                                })
                                .collect_view()}
                        </select>
                    </div>
                </div>

                // Rust WASM Instant Search Bar + Ctrl+K Trigger
                <div class="relative flex-1 min-w-[260px] max-w-md">
                    <svg
                        class="pointer-events-none absolute left-3.5 top-1/2 -translate-y-1/2 text-slate-400"
                        width="15"
                        height="15"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="2"
                    >
                        <circle cx="11" cy="11" r="8" />
                        <path d="m21 21-4.3-4.3" />
                    </svg>
                    <input
                        type="search"
                        placeholder="WASM Instant Search: CS-501, algo, dec 2023..."
                        class="h-9 w-full rounded-lg border border-slate-400/25 bg-[#11243E] pl-9 pr-16 text-xs text-slate-100 placeholder-slate-400 outline-none transition-colors duration-200 focus:border-blue-400 focus:ring-2 focus:ring-blue-500/25"
                        prop:value=search_query
                        on:input=move |ev| set_search_query.set(event_target_value(&ev))
                    />
                    <button
                        type="button"
                        title="Open Spotlight Command Palette (Ctrl+K)"
                        class="gpu-press absolute right-2 top-1/2 -translate-y-1/2 rounded border border-slate-400/30 bg-white/10 px-1.5 py-0.5 font-mono text-[10px] font-semibold text-slate-300 hover:bg-white/20 hover:text-white"
                        on:click=move |_| on_open_palette.call(())
                    >
                        "Ctrl+K"
                    </button>
                </div>

                // Navigation Links
                <nav class="flex items-center gap-1" aria-label="Primary Navigation">
                    {NAV_LINKS
                        .into_iter()
                        .map(|link| {
                            let is_active = move || active_nav.get() == link;
                            view! {
                                <button
                                    type="button"
                                    class=move || {
                                        if is_active() {
                                            "gpu-press inline-flex items-center gap-1.5 rounded-lg bg-blue-600/25 px-3 py-1.5 text-xs font-semibold text-white ring-1 ring-blue-400/40"
                                        } else {
                                            "gpu-press inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-medium text-slate-300 hover:bg-white/10 hover:text-white"
                                        }
                                    }
                                    on:click=move |_| set_active_nav.set(link)
                                >
                                    <span>{link}</span>
                                    {move || {
                                        if link == "Saved" {
                                            view! {
                                                <span class="rounded-full bg-blue-600 px-1.5 py-0.5 font-mono text-[10px] font-bold text-white">
                                                    {saved_count.get()}
                                                </span>
                                            }
                                            .into_view()
                                        } else {
                                            ().into_view()
                                        }
                                    }}
                                </button>
                            }
                        })
                        .collect_view()}
                    <button
                        type="button"
                        class="gpu-press ml-1 rounded-lg border border-slate-400/25 bg-white/5 px-2.5 py-1.5 font-mono text-[11px] font-semibold text-slate-300 hover:bg-white/15 hover:text-white"
                        on:click=move |_| on_open_admin.call(())
                    >
                        "Admin"
                    </button>
                </nav>
            </div>
        </header>
    }
}
