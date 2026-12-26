use leptos::*;

use crate::data::{ApiPaper, BRANCHES, SEMESTERS, UNIVERSITIES};
use crate::search::fuzzy_match_score;

#[derive(Clone, Debug)]
enum PaletteAction {
    SelectUniversity(&'static str),
    SelectBranch(&'static str),
    SelectSemester(&'static str),
    OpenPaper(i64),
}

#[derive(Clone, Debug)]
struct PaletteItem {
    category: &'static str,
    label: String,
    subtitle: String,
    score: i32,
    action: PaletteAction,
}

#[component]
pub fn CommandPalette(
    is_open: ReadSignal<bool>,
    set_is_open: WriteSignal<bool>,
    papers: Signal<Vec<ApiPaper>>,
    on_select_univ: Callback<&'static str>,
    on_select_branch: Callback<Option<&'static str>>,
    on_select_sem: Callback<Option<&'static str>>,
    on_open_paper: Callback<i64>,
) -> impl IntoView {
    let (palette_query, set_palette_query) = create_signal(String::new());
    let input_ref = create_node_ref::<html::Input>();

    create_effect(move |_| {
        if is_open.get() {
            set_palette_query.set(String::new());
            if let Some(el) = input_ref.get() {
                let _ = el.focus();
            }
        }
    });

    let results = Signal::derive(move || {
        let q = palette_query.get();
        let mut items: Vec<PaletteItem> = Vec::new();

        for u in UNIVERSITIES {
            let hay = format!("{} {} {}", u.short_name, u.full_name, u.location);
            if let Some(score) = fuzzy_match_score(&q, &hay) {
                items.push(PaletteItem {
                    category: if u.is_live { "UNIVERSITY · LIVE" } else { "UNIVERSITY · SOON" },
                    label: u.short_name.to_string(),
                    subtitle: format!("{} ({})", u.full_name, u.location),
                    score: score + 20,
                    action: PaletteAction::SelectUniversity(u.slug),
                });
            }
        }

        for b in BRANCHES {
            let hay = format!("Branch {b} Engineering");
            if let Some(score) = fuzzy_match_score(&q, &hay) {
                items.push(PaletteItem {
                    category: "BRANCH",
                    label: format!("{b} Engineering"),
                    subtitle: format!("Filter archive to {b} branch"),
                    score,
                    action: PaletteAction::SelectBranch(b),
                });
            }
        }

        for s in SEMESTERS {
            let hay = format!("{s} Semester B.Tech");
            if let Some(score) = fuzzy_match_score(&q, &hay) {
                items.push(PaletteItem {
                    category: "SEMESTER",
                    label: format!("{s} Semester"),
                    subtitle: format!("Jump to {s} Sem papers"),
                    score: score - 5,
                    action: PaletteAction::SelectSemester(s),
                });
            }
        }

        for p in papers.get() {
            let hay = format!("{} {} {} {}", p.code, p.subject, p.session, p.branch_code);
            if let Some(score) = fuzzy_match_score(&q, &hay) {
                items.push(PaletteItem {
                    category: "PAPER",
                    label: format!("{}: {} ({})", p.code, p.subject, p.session),
                    subtitle: format!("{} · {} · {}", p.semester_label, p.branch_code, p.exam_type),
                    score: score + 30,
                    action: PaletteAction::OpenPaper(p.id),
                });
            }
        }

        items.sort_by(|a, b| b.score.cmp(&a.score));
        items.truncate(10);
        items
    });

    let execute_action = move |action: PaletteAction| {
        match action {
            PaletteAction::SelectUniversity(slug) => on_select_univ.call(slug),
            PaletteAction::SelectBranch(b) => on_select_branch.call(Some(b)),
            PaletteAction::SelectSemester(s) => on_select_sem.call(Some(s)),
            PaletteAction::OpenPaper(id) => on_open_paper.call(id),
        }
        set_is_open.set(false);
    };

    view! {
        {move || {
            if !is_open.get() {
                return ().into_view();
            }

            view! {
                <div
                    class="fixed inset-0 z-50 flex items-start justify-center bg-[#060E1B]/70 pt-20 px-4 backdrop-blur-sm"
                    on:click=move |_| set_is_open.set(false)
                >
                    <div
                        class="gpu-card w-full max-w-xl overflow-hidden rounded-2xl border border-slate-400/25 bg-[#0B192C]/95 text-slate-100 shadow-[0_28px_70px_rgba(0,0,0,0.65)] backdrop-blur-xl"
                        on:click=move |ev| ev.stop_propagation()
                    >
                        // Spotlight Input
                        <div class="flex items-center gap-3 border-b border-slate-400/20 px-4 py-3.5">
                            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="#60A5FA" stroke-width="2">
                                <circle cx="11" cy="11" r="8" />
                                <path d="m21 21-4.3-4.3" />
                            </svg>
                            <input
                                node_ref=input_ref
                                type="text"
                                placeholder="Jump to university, branch, semester, or paper (e.g., CS-501, algo, aktu)..."
                                class="w-full bg-transparent text-sm text-white placeholder-slate-400 outline-none"
                                prop:value=palette_query
                                on:input=move |ev| set_palette_query.set(event_target_value(&ev))
                                on:keydown=move |ev| {
                                    if ev.key() == "Escape" {
                                        set_is_open.set(false);
                                    } else if ev.key() == "Enter" {
                                        if let Some(first) = results.get().into_iter().next() {
                                            execute_action(first.action);
                                        }
                                    }
                                }
                            />
                            <kbd class="rounded border border-slate-500/40 bg-white/10 px-1.5 py-0.5 font-mono text-[10px] text-slate-300">
                                "ESC"
                            </kbd>
                        </div>

                        // Spotlight Results
                        <div class="max-h-80 overflow-y-auto p-2">
                            {move || {
                                let list = results.get();
                                if list.is_empty() {
                                    view! {
                                        <p class="px-4 py-8 text-center text-xs text-slate-400">
                                            "No matching university, branch, semester, or paper."
                                        </p>
                                    }
                                    .into_view()
                                } else {
                                    list.into_iter()
                                        .map(|item| {
                                            let act = item.action.clone();
                                            view! {
                                                <button
                                                    type="button"
                                                    class="gpu-press flex w-full items-center justify-between rounded-xl px-3.5 py-2.5 text-left hover:bg-blue-600/25"
                                                    on:click=move |_| execute_action(act.clone())
                                                >
                                                    <div>
                                                        <p class="text-xs font-semibold text-white">{item.label}</p>
                                                        <p class="text-[11px] text-slate-400">{item.subtitle}</p>
                                                    </div>
                                                    <span class="rounded border border-blue-400/25 bg-blue-500/15 px-2 py-0.5 font-mono text-[10px] font-semibold text-blue-300">
                                                        {item.category}
                                                    </span>
                                                </button>
                                            }
                                        })
                                        .collect_view()
                                }
                            }}
                        </div>
                    </div>
                </div>
            }
            .into_view()
        }}
    }
}
