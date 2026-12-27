use leptos::*;

use crate::data::{UniversityDto, NAV_LINKS};

#[component]
pub fn Navbar(
    universities: Signal<Vec<UniversityDto>>,
    active_univ: ReadSignal<Option<String>>,
    on_select_univ: Callback<Option<String>>,
    search_query: ReadSignal<String>,
    set_search_query: WriteSignal<String>,
    active_nav: ReadSignal<&'static str>,
    set_active_nav: WriteSignal<&'static str>,
    on_open_palette: Callback<()>,
    on_open_admin: Callback<()>,
) -> impl IntoView {
    view! {
        <header class="sticky top-0 z-40 border-b border-slate-400/20 bg-[#0B192C]/95 backdrop-blur-md shadow-lg">
            <div class="mx-auto flex max-w-[1380px] flex-wrap items-center justify-between gap-4 px-6 py-3">
                <div class="flex items-center gap-3">
                    <div class="flex h-10 w-10 items-center justify-center rounded-xl border border-blue-400/30 bg-[#122645] shadow-inner">
                        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="#93C5FD" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                            <path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H20v20H6.5a2.5 2.5 0 0 1 0-5H20" />
                            <path d="M8 7h8" />
                            <path d="M8 11h6" />
                        </svg>
                    </div>
                    <div>
                        <span class="text-sm font-bold tracking-wider text-slate-50">"PYQ NOTEBOOK"</span>
                        <select
                            aria-label="Select University"
                            class="block mt-0.5 cursor-pointer bg-transparent text-xs font-medium text-slate-300 outline-none hover:text-white"
                            on:change=move |ev| {
                                let val = event_target_value(&ev);
                                if val.is_empty() {
                                    on_select_univ.call(None);
                                } else {
                                    on_select_univ.call(Some(val));
                                }
                            }
                        >
                            <option value="" selected=move || active_univ.get().is_none() class="bg-[#0B192C] text-slate-100">
                                "All Universities"
                            </option>
                            {move || universities.get().into_iter().map(|u| {
                                let slug = u.slug.clone();
                                let selected = move || active_univ.get().as_deref() == Some(slug.as_str());
                                view! {
                                    <option value=u.slug.clone() selected=selected class="bg-[#0B192C] text-slate-100">
                                        {format!("{} ({})", u.name, u.city)}
                                    </option>
                                }
                            }).collect_view()}
                        </select>
                    </div>
                </div>

                <div class="relative flex-1 min-w-[240px] max-w-md">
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
                        placeholder="Search uploaded papers..."
                        class="h-9 w-full rounded-lg border border-slate-400/25 bg-[#11243E] pl-9 pr-16 text-xs text-slate-100 placeholder-slate-400 outline-none transition-colors duration-200 focus:border-blue-400 focus:ring-2 focus:ring-blue-500/25"
                        prop:value=search_query
                        on:input=move |ev| set_search_query.set(event_target_value(&ev))
                    />
                    <button
                        type="button"
                        title="Open Command Palette (Ctrl+K)"
                        class="gpu-press absolute right-2 top-1/2 -translate-y-1/2 rounded border border-slate-400/30 bg-white/10 px-1.5 py-0.5 font-mono text-[10px] font-semibold text-slate-300 hover:bg-white/20 hover:text-white"
                        on:click=move |_| on_open_palette.call(())
                    >
                        "Ctrl+K"
                    </button>
                </div>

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
                                            "gpu-press inline-flex items-center rounded-lg bg-blue-600/25 px-3 py-1.5 text-xs font-semibold text-white ring-1 ring-blue-400/40"
                                        } else {
                                            "gpu-press inline-flex items-center rounded-lg px-3 py-1.5 text-xs font-medium text-slate-300 hover:bg-white/10 hover:text-white"
                                        }
                                    }
                                    on:click=move |_| set_active_nav.set(link)
                                >
                                    {link}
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
