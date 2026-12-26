use leptos::*;

use crate::data::{BRANCHES, SEMESTERS};

#[component]
pub fn Sidebar(
    selected_branch: ReadSignal<Option<&'static str>>,
    set_selected_branch: WriteSignal<Option<&'static str>>,
    selected_semester: ReadSignal<Option<&'static str>>,
    set_selected_semester: WriteSignal<Option<&'static str>>,
    on_reset: Callback<()>,
) -> impl IntoView {
    view! {
        <aside class="flex flex-col gap-5 rounded-t-xl lg:rounded-l-xl lg:rounded-tr-none border-b lg:border-b-0 lg:border-r border-[#dfdbd0] bg-[#f4f1e8] p-5">
            <div class="flex items-center justify-between border-b border-[#d7d2c5] pb-2.5">
                <span class="font-mono text-[11px] font-semibold tracking-widest text-slate-600">"LAB INDEX"</span>
                <button
                    type="button"
                    class="gpu-press rounded border border-blue-700/25 px-2 py-0.5 font-mono text-[11px] font-medium text-blue-700 hover:bg-blue-700 hover:text-white"
                    on:click=move |_| on_reset.call(())
                >
                    "Reset"
                </button>
            </div>

            // Divider 01: Branches
            <section class="flex flex-col gap-2.5">
                <div class="flex items-center gap-2 rounded-r-md border-l-[3px] border-[#0B192C] bg-[#eae5d9] px-2.5 py-1.5">
                    <span class="font-mono text-[11px] font-bold text-red-700">"01"</span>
                    <h2 class="text-xs font-bold uppercase tracking-wide text-slate-900">"Branches"</h2>
                </div>
                <div class="grid grid-cols-3 gap-1.5">
                    <button
                        type="button"
                        class=move || {
                            if selected_branch.get().is_none() {
                                "gpu-press col-span-3 h-8 rounded-md bg-[#0B192C] font-mono text-xs font-semibold text-white shadow-sm"
                            } else {
                                "gpu-press col-span-3 h-8 rounded-md border border-[#d5d0c3] bg-white font-mono text-xs font-semibold text-slate-700 hover:border-[#0B192C]"
                            }
                        }
                        on:click=move |_| set_selected_branch.set(None)
                    >
                        "All Branches"
                    </button>
                    {BRANCHES
                        .into_iter()
                        .map(|branch| {
                            let active = move || selected_branch.get() == Some(branch);
                            view! {
                                <button
                                    type="button"
                                    class=move || {
                                        if active() {
                                            "gpu-press h-8 rounded-md bg-[#0B192C] font-mono text-xs font-semibold text-white shadow-sm"
                                        } else {
                                            "gpu-press h-8 rounded-md border border-[#d5d0c3] bg-white font-mono text-xs font-semibold text-slate-700 hover:border-[#0B192C]"
                                        }
                                    }
                                    on:click=move |_| set_selected_branch.set(Some(branch))
                                >
                                    {branch}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </section>

            // Divider 02: Semesters
            <section class="flex flex-col gap-2.5">
                <div class="flex items-center gap-2 rounded-r-md border-l-[3px] border-[#0B192C] bg-[#eae5d9] px-2.5 py-1.5">
                    <span class="font-mono text-[11px] font-bold text-red-700">"02"</span>
                    <h2 class="text-xs font-bold uppercase tracking-wide text-slate-900">"Semesters"</h2>
                </div>
                <div class="grid grid-cols-3 gap-1.5">
                    <button
                        type="button"
                        class=move || {
                            if selected_semester.get().is_none() {
                                "gpu-press col-span-3 h-8 rounded-md bg-blue-700 font-mono text-xs font-semibold text-white shadow-sm"
                            } else {
                                "gpu-press col-span-3 h-8 rounded-md border border-[#d5d0c3] bg-white font-mono text-xs font-medium text-slate-700 hover:border-blue-700"
                            }
                        }
                        on:click=move |_| set_selected_semester.set(None)
                    >
                        "All Semesters"
                    </button>
                    {SEMESTERS
                        .into_iter()
                        .map(|sem| {
                            let active = move || selected_semester.get() == Some(sem);
                            view! {
                                <button
                                    type="button"
                                    class=move || {
                                        if active() {
                                            "gpu-press h-8 rounded-md bg-blue-700 font-mono text-xs font-semibold text-white shadow-sm"
                                        } else {
                                            "gpu-press h-8 rounded-md border border-[#d5d0c3] bg-white font-mono text-xs font-medium text-slate-700 hover:border-blue-700"
                                        }
                                    }
                                    on:click=move |_| set_selected_semester.set(Some(sem))
                                >
                                    {sem}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </section>

            // Engineering Stamp
            <div class="mt-auto rounded-md border border-dashed border-[#b8b2a2] bg-white/60 p-3 font-mono text-[10.5px] text-slate-600">
                <div class="flex justify-between">
                    <span>"BOARD"</span>
                    <span class="font-semibold text-slate-900">"RGPV, BHOPAL"</span>
                </div>
                <div class="mt-1 flex justify-between">
                    <span>"MODULE"</span>
                    <span class="font-semibold text-slate-900">"01 · ARCHIVE"</span>
                </div>
            </div>
        </aside>
    }
}
