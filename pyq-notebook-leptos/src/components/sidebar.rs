use leptos::*;

#[component]
pub fn Sidebar(
    available_branches: Signal<Vec<String>>,
    available_semesters: Signal<Vec<i64>>,
    selected_branch: ReadSignal<Option<String>>,
    set_selected_branch: WriteSignal<Option<String>>,
    selected_semester: ReadSignal<Option<i64>>,
    set_selected_semester: WriteSignal<Option<i64>>,
    on_reset: Callback<()>,
) -> impl IntoView {
    view! {
        <aside class="flex flex-col gap-5 rounded-t-xl lg:rounded-l-xl lg:rounded-tr-none border-b lg:border-b-0 lg:border-r border-[#dfdbd0] bg-[#f4f1e8] p-5">
            <div class="flex items-center justify-between border-b border-[#d7d2c5] pb-2.5">
                <span class="font-mono text-[11px] font-semibold tracking-widest text-slate-600">"FILTERS"</span>
                <button
                    type="button"
                    class="gpu-press rounded border border-blue-700/25 px-2 py-0.5 font-mono text-[11px] font-medium text-blue-700 hover:bg-blue-700 hover:text-white"
                    on:click=move |_| on_reset.call(())
                >
                    "Reset"
                </button>
            </div>

            // Divider 01: Branches (populated dynamically from uploaded data)
            <section class="flex flex-col gap-2.5">
                <div class="flex items-center gap-2 rounded-r-md border-l-[3px] border-[#0B192C] bg-[#eae5d9] px-2.5 py-1.5">
                    <span class="font-mono text-[11px] font-bold text-red-700">"01"</span>
                    <h2 class="text-xs font-bold uppercase tracking-wide text-slate-900">"Branch"</h2>
                </div>
                <div class="flex flex-wrap gap-1.5">
                    <button
                        type="button"
                        class=move || {
                            if selected_branch.get().is_none() {
                                "gpu-press w-full h-8 rounded-md bg-[#0B192C] font-mono text-xs font-semibold text-white shadow-sm"
                            } else {
                                "gpu-press w-full h-8 rounded-md border border-[#d5d0c3] bg-white font-mono text-xs font-semibold text-slate-700 hover:border-[#0B192C]"
                            }
                        }
                        on:click=move |_| set_selected_branch.set(None)
                    >
                        "All Branches"
                    </button>
                    {move || {
                        let branches = available_branches.get();
                        if branches.is_empty() {
                            view! {
                                <p class="w-full py-1 font-mono text-[11px] text-slate-400">"No branches yet"</p>
                            }.into_view()
                        } else {
                            branches.into_iter().map(|b| {
                                let b_val = b.clone();
                                let b_cmp = b.clone();
                                let active = move || selected_branch.get().as_deref() == Some(b_cmp.as_str());
                                view! {
                                    <button
                                        type="button"
                                        class=move || {
                                            if active() {
                                                "gpu-press px-3 h-8 rounded-md bg-[#0B192C] font-mono text-xs font-semibold text-white"
                                            } else {
                                                "gpu-press px-3 h-8 rounded-md border border-[#d5d0c3] bg-white font-mono text-xs font-semibold text-slate-700 hover:border-[#0B192C]"
                                            }
                                        }
                                        on:click=move |_| set_selected_branch.set(Some(b_val.clone()))
                                    >
                                        {b}
                                    </button>
                                }
                            }).collect_view()
                        }
                    }}
                </div>
            </section>

            // Divider 02: Semesters (populated dynamically from uploaded data)
            <section class="flex flex-col gap-2.5">
                <div class="flex items-center gap-2 rounded-r-md border-l-[3px] border-[#0B192C] bg-[#eae5d9] px-2.5 py-1.5">
                    <span class="font-mono text-[11px] font-bold text-red-700">"02"</span>
                    <h2 class="text-xs font-bold uppercase tracking-wide text-slate-900">"Semester"</h2>
                </div>
                <div class="flex flex-wrap gap-1.5">
                    <button
                        type="button"
                        class=move || {
                            if selected_semester.get().is_none() {
                                "gpu-press w-full h-8 rounded-md bg-blue-700 font-mono text-xs font-semibold text-white shadow-sm"
                            } else {
                                "gpu-press w-full h-8 rounded-md border border-[#d5d0c3] bg-white font-mono text-xs font-medium text-slate-700 hover:border-blue-700"
                            }
                        }
                        on:click=move |_| set_selected_semester.set(None)
                    >
                        "All Semesters"
                    </button>
                    {move || {
                        let sems = available_semesters.get();
                        if sems.is_empty() {
                            view! {
                                <p class="w-full py-1 font-mono text-[11px] text-slate-400">"No semesters yet"</p>
                            }.into_view()
                        } else {
                            sems.into_iter().map(|s| {
                                let active = move || selected_semester.get() == Some(s);
                                view! {
                                    <button
                                        type="button"
                                        class=move || {
                                            if active() {
                                                "gpu-press px-3 h-8 rounded-md bg-blue-700 font-mono text-xs font-semibold text-white"
                                            } else {
                                                "gpu-press px-3 h-8 rounded-md border border-[#d5d0c3] bg-white font-mono text-xs font-medium text-slate-700 hover:border-blue-700"
                                            }
                                        }
                                        on:click=move |_| set_selected_semester.set(Some(s))
                                    >
                                        {format!("Sem {s}")}
                                    </button>
                                }
                            }).collect_view()
                        }
                    }}
                </div>
            </section>
        </aside>
    }
}
