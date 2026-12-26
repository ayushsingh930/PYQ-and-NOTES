(() => {
  const QUESTIONS = [
    {
      num: 1,
      marks: '14 Marks (a: 7, b: 7)',
      prompt: 'Design a Deterministic Finite Automaton (DFA) over Σ = {a, b} that accepts all strings ending with "abb". Also convert the NFA (a|b)*abb into its minimal DFA.',
      typedSteps: [
        {
          label: 'STEP 1 · FORMAL 5-TUPLE DEFINITION',
          text: 'Define DFA M = (Q, Σ, δ, q₀, F) where Q = {q₀, q₁, q₂, q₃}, Σ = {a, b}, initial state q₀, and accepting state F = {q₃}.',
          math: 'δ(q₀,a)=q₁, δ(q₀,b)=q₀ | δ(q₁,a)=q₁, δ(q₁,b)=q₂ | δ(q₂,a)=q₁, δ(q₂,b)=q₃ | δ(q₃,a)=q₁, δ(q₃,b)=q₀'
        },
        {
          label: 'STEP 2 · HANDWRITTEN DERIVATION & INSIGHT',
          handwritten: 'Track the longest suffix matching "abb": q₀ (empty), q₁ ("a"), q₂ ("ab"), q₃ ("abb" — Accept!). On seeing "a" from q₃, we still have a fresh "a" prefix, so jump to q₁.'
        }
      ],
      diagramCaption: 'Fig 1.1 — Minimal 4-State DFA for L = { w ∈ {a,b}* | w ends with "abb" }',
      diagramSvg: `
        <svg width="420" height="115" viewBox="0 0 420 115" fill="none" xmlns="http://www.w3.org/2000/svg">
          <defs>
            <marker id="arr" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
              <path d="M 0 1 L 10 5 L 0 9 z" fill="#2563EB"/>
            </marker>
          </defs>
          <line x1="12" y1="60" x2="46" y2="60" stroke="#2563EB" stroke-width="1.8" marker-end="url(#arr)"/>
          <circle cx="70" cy="60" r="20" fill="#EFF6FF" stroke="#1E40AF" stroke-width="2"/>
          <text x="70" y="64" text-anchor="middle" font-family="JetBrains Mono" font-size="12" fill="#0F172A">q₀</text>

          <line x1="90" y1="60" x2="148" y2="60" stroke="#2563EB" stroke-width="1.8" marker-end="url(#arr)"/>
          <text x="119" y="53" text-anchor="middle" font-family="JetBrains Mono" font-size="11" fill="#1D4ED8">a</text>

          <circle cx="170" cy="60" r="20" fill="#EFF6FF" stroke="#1E40AF" stroke-width="2"/>
          <text x="170" y="64" text-anchor="middle" font-family="JetBrains Mono" font-size="12" fill="#0F172A">q₁</text>

          <line x1="190" y1="60" x2="248" y2="60" stroke="#2563EB" stroke-width="1.8" marker-end="url(#arr)"/>
          <text x="219" y="53" text-anchor="middle" font-family="JetBrains Mono" font-size="11" fill="#1D4ED8">b</text>

          <circle cx="270" cy="60" r="20" fill="#EFF6FF" stroke="#1E40AF" stroke-width="2"/>
          <text x="270" y="64" text-anchor="middle" font-family="JetBrains Mono" font-size="12" fill="#0F172A">q₂</text>

          <line x1="290" y1="60" x2="348" y2="60" stroke="#2563EB" stroke-width="1.8" marker-end="url(#arr)"/>
          <text x="319" y="53" text-anchor="middle" font-family="JetBrains Mono" font-size="11" fill="#1D4ED8">b</text>

          <circle cx="372" cy="60" r="22" fill="#ECFDF5" stroke="#047857" stroke-width="2"/>
          <circle cx="372" cy="60" r="17" fill="none" stroke="#047857" stroke-width="1.5"/>
          <text x="372" y="64" text-anchor="middle" font-family="JetBrains Mono" font-size="12" fill="#065F46">q₃</text>

          <path d="M 162 41 C 155 15, 185 15, 178 41" stroke="#2563EB" stroke-width="1.5" fill="none" marker-end="url(#arr)"/>
          <text x="170" y="16" text-anchor="middle" font-family="JetBrains Mono" font-size="11" fill="#1D4ED8">a</text>

          <path d="M 366 82 C 300 112, 130 112, 76 82" stroke="#64748B" stroke-width="1.4" stroke-dasharray="4 3" fill="none" marker-end="url(#arr)"/>
          <text x="220" y="108" text-anchor="middle" font-family="JetBrains Mono" font-size="10" fill="#475569">b → q₀</text>
        </svg>
      `
    },
    {
      num: 2,
      marks: '14 Marks',
      prompt: 'State and prove the Pumping Lemma for Regular Languages. Using it, prove that L = { aⁿbⁿ | n ≥ 0 } is not regular.',
      typedSteps: [
        {
          label: 'STEP 1 · PUMPING LEMMA STATEMENT',
          text: 'If L is regular, there exists a pumping length p ≥ 1 such that every string s ∈ L with |s| ≥ p can be decomposed as s = xyz satisfying:',
          math: '1) |xy| ≤ p    2) |y| ≥ 1    3) ∀i ≥ 0,  xyⁱz ∈ L'
        },
        {
          label: 'STEP 2 · PROOF BY CONTRADICTION FOR L = { aⁿbⁿ }',
          handwritten: 'Assume L is regular with pumping length p. Choose s = aᵖbᵖ ∈ L. Since |xy| ≤ p, y consists solely of a’s (y = aᵏ, k ≥ 1). Pumping i = 2 gives xy²z = a^(p+k)bᵖ ∉ L because p + k > p. Contradiction! Hence L is NOT regular.'
        }
      ],
      diagramCaption: 'Fig 2.1 — String Decomposition s = x · y · z within first p symbols',
      diagramSvg: `
        <svg width="380" height="72" viewBox="0 0 380 72" fill="none" xmlns="http://www.w3.org/2000/svg">
          <rect x="20" y="20" width="90" height="28" rx="4" fill="#EFF6FF" stroke="#2563EB"/>
          <text x="65" y="38" text-anchor="middle" font-family="JetBrains Mono" font-size="12" fill="#1E40AF">x (a...a)</text>
          <rect x="110" y="20" width="75" height="28" rx="4" fill="#FEF2F2" stroke="#DC2626"/>
          <text x="147" y="38" text-anchor="middle" font-family="JetBrains Mono" font-size="12" fill="#991B1B">y = aᵏ</text>
          <rect x="185" y="20" width="175" height="28" rx="4" fill="#F8FAFC" stroke="#64748B"/>
          <text x="272" y="38" text-anchor="middle" font-family="JetBrains Mono" font-size="12" fill="#334155">z (a^(p-k) bᵖ)</text>
          <text x="102" y="64" text-anchor="middle" font-family="JetBrains Mono" font-size="10" fill="#475569">|xy| ≤ p</text>
        </svg>
      `
    },
    {
      num: 3,
      marks: '14 Marks',
      prompt: 'Differentiate between Moore and Mealy machines. Design a Mealy machine that outputs the 2’s complement of a binary number read from LSB to MSB.',
      typedSteps: [
        {
          label: 'STEP 1 · COMPARISON',
          text: 'Moore Machine output depends only on the current state: λ: Q → Δ. Mealy Machine output depends on both current state and input symbol: λ: Q × Σ → Δ.',
          math: 'Mealy states ≤ Moore states (at most |Δ| × |Q_Mealy| states when converting Mealy → Moore).'
        },
        {
          label: 'STEP 2 · 2’S COMPLEMENT MEALY LOGIC (LSB → MSB)',
          handwritten: 'Keep bits unchanged until the first "1" is seen (output "1", move to state q₁). After the first "1", invert every subsequent bit (0→1, 1→0) in q₁.'
        }
      ],
      diagramCaption: 'Fig 3.1 — 2-State Mealy Machine for 2’s Complement',
      diagramSvg: `
        <svg width="340" height="84" viewBox="0 0 340 84" fill="none" xmlns="http://www.w3.org/2000/svg">
          <defs>
            <marker id="arr3" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto">
              <path d="M 0 1 L 10 5 L 0 9 z" fill="#2563EB"/>
            </marker>
          </defs>
          <circle cx="90" cy="48" r="21" fill="#EFF6FF" stroke="#1E40AF" stroke-width="2"/>
          <text x="90" y="52" text-anchor="middle" font-family="JetBrains Mono" font-size="12" fill="#0F172A">q₀</text>
          <line x1="111" y1="48" x2="215" y2="48" stroke="#2563EB" stroke-width="1.8" marker-end="url(#arr3)"/>
          <text x="163" y="40" text-anchor="middle" font-family="JetBrains Mono" font-size="11" fill="#1D4ED8">1 / 1</text>
          <circle cx="238" cy="48" r="21" fill="#ECFDF5" stroke="#047857" stroke-width="2"/>
          <text x="238" y="52" text-anchor="middle" font-family="JetBrains Mono" font-size="12" fill="#065F46">q₁</text>
          <path d="M 82 28 C 75 4, 105 4, 98 28" stroke="#2563EB" stroke-width="1.5" fill="none" marker-end="url(#arr3)"/>
          <text x="90" y="12" text-anchor="middle" font-family="JetBrains Mono" font-size="10" fill="#1D4ED8">0 / 0</text>
          <path d="M 230 28 C 223 4, 253 4, 246 28" stroke="#047857" stroke-width="1.5" fill="none" marker-end="url(#arr3)"/>
          <text x="238" y="12" text-anchor="middle" font-family="JetBrains Mono" font-size="10" fill="#047857">0/1, 1/0</text>
        </svg>
      `
    },
    {
      num: 4,
      marks: '14 Marks',
      prompt: 'Convert the following Context-Free Grammar (CFG) into Chomsky Normal Form (CNF): S → aAbB, A → aA | a, B → bB | b.',
      typedSteps: [
        {
          label: 'STEP 1 · REPLACE TERMINALS IN MIXED PRODUCTIONS',
          text: 'Introduce non-terminals Cₐ → a and C_b → b so every production of length ≥ 2 contains only non-terminals.',
          math: 'S → Cₐ A C_b B,   A → Cₐ A | a,   B → C_b B | b,   Cₐ → a,   C_b → b'
        },
        {
          label: 'STEP 2 · BINARIZE LONG RHS (LENGTH > 2)',
          handwritten: 'Break S → Cₐ A C_b B into binary rules using X₁, X₂: S → Cₐ X₁, X₁ → A X₂, X₂ → C_b B. Now every rule is either A → BC or A → a!'
        }
      ],
      diagramCaption: 'CNF Check: All productions satisfy A → BC or A → a',
      diagramSvg: ''
    },
    {
      num: 5,
      marks: '14 Marks',
      prompt: 'Construct a Pushdown Automaton (PDA) accepting L = { w c wᴿ | w ∈ {a, b}* } by empty stack / final state.',
      typedSteps: [
        {
          label: 'STEP 1 · PDA TRANSITION STRATEGY',
          text: 'Push every symbol of w onto the stack in state q₀. On reading center marker "c", transition to q₁ without modifying stack. In q₁, pop matching symbols for wᴿ.',
          math: 'δ(q₀, a, X) = (q₀, aX) | δ(q₀, c, X) = (q₁, X) | δ(q₁, a, a) = (q₁, ε) | δ(q₁, ε, Z₀) = (q_f, Z₀)'
        },
        {
          label: 'STEP 2 · KEY INSIGHT',
          handwritten: 'Deterministic PDA (DPDA) suffices here because "c" explicitly marks the midpoint of the palindrome.'
        }
      ],
      diagramCaption: 'Fig 5.1 — PDA Stack & Control Flow',
      diagramSvg: ''
    },
    {
      num: 6,
      marks: '14 Marks',
      prompt: 'Design a Turing Machine (TM) that accepts the language L = { aⁿbⁿcⁿ | n ≥ 1 }. Show the Instantaneous Descriptions (IDs) for input "aabbcc".',
      typedSteps: [
        {
          label: 'STEP 1 · ZIG-ZAG MARKING ALGORITHM',
          text: '1) Replace leftmost "a" with X, scan right to first "b" and replace with Y, scan right to first "c" and replace with Z. 2) Rewind left to X, repeat until all a, b, c are marked.',
          math: 'ID Trace: q₀ aabbcc ⊢ Xq₁abbcc ⊢ ... ⊢ XYZq₄YZ ⊢* q_accept'
        },
        {
          label: 'STEP 2 · COMPLEXITY NOTE',
          handwritten: 'A single-tape TM takes O(n²) steps to verify aⁿbⁿcⁿ, which is a Context-Sensitive Language (Type-1).'
        }
      ],
      diagramCaption: 'Turing Machine Tape: [ X | X | Y | Y | Z | Z | ⊔ ]',
      diagramSvg: ''
    },
    {
      num: 7,
      marks: '14 Marks',
      prompt: 'Explain the Chomsky Hierarchy of formal languages with grammar restrictions, accepting automata, and examples for each type.',
      typedSteps: [
        {
          label: 'STEP 1 · FOUR LEVELS OF CHOMSKY HIERARCHY',
          text: 'Type-3 (Regular): A → aB | a (Finite Automaton) ⊂ Type-2 (Context-Free): A → γ (PDA) ⊂ Type-1 (Context-Sensitive): αAβ → αγβ (LBA) ⊂ Type-0 (Recursively Enumerable): α → β (Turing Machine).',
          math: 'L(Type-3) ⊂ L(Type-2) ⊂ L(Type-1) ⊂ L(Type-0)'
        },
        {
          label: 'STEP 2 · EXAM MEMORY HOOK',
          handwritten: 'Each strict inclusion is witnessed by: aⁿbⁿ (Type-2 \\ Type-3), aⁿbⁿcⁿ (Type-1 \\ Type-2), and L_halt (Type-0 \\ Type-1).'
        }
      ],
      diagramCaption: 'Chomsky Nested Inclusion Summary',
      diagramSvg: ''
    },
    {
      num: 8,
      marks: '14 Marks',
      prompt: 'Write short notes on: (a) Halting Problem of Turing Machines and its undecidability, (b) Post Correspondence Problem (PCP).',
      typedSteps: [
        {
          label: 'STEP 1 · HALTING PROBLEM UNDECIDABILITY',
          text: 'Assume a decider H(M, w) halts and outputs YES if M halts on w, else NO. Construct D(M): if H(M, M) = YES then loop forever, else halt. Running D(D) yields a contradiction.',
          math: 'D(D) halts ⟺ H(D, D) = NO ⟺ D(D) loops forever (Contradiction!)'
        },
        {
          label: 'STEP 2 · POST CORRESPONDENCE PROBLEM (PCP)',
          handwritten: 'Given domino pairs (t₁, b₁), ..., (tₖ, bₖ), does there exist a sequence i₁...iₘ (m ≥ 1) such that t_{i₁}...t_{iₘ} = b_{i₁}...b_{iₘ}? Undecidable in general (reducible from A_TM).'
        }
      ],
      diagramCaption: 'Diagonalization & Reduction Summary',
      diagramSvg: ''
    }
  ];

  const state = {
    activeQ: 1,
    nightMode: false,
    bookmarked: new Set([1])
  };

  const questionsList = document.getElementById('questionsList');
  const solutionContainer = document.getElementById('solutionContainer');
  const solutionQuickPills = document.getElementById('solutionQuickPills');
  const questionSlider = document.getElementById('questionSlider');
  const activeQuestionBadge = document.getElementById('activeQuestionBadge');
  const centerSpiralSpine = document.getElementById('centerSpiralSpine');
  const toggleNightModeBtn = document.getElementById('toggleNightModeBtn');
  const bookmarkQuestionBtn = document.getElementById('bookmarkQuestionBtn');
  const bookmarkBtnLabel = document.getElementById('bookmarkBtnLabel');
  const viewerModal = document.getElementById('viewerModal');
  const viewerModalEyebrow = document.getElementById('viewerModalEyebrow');
  const viewerModalTitle = document.getElementById('viewerModalTitle');
  const viewerModalBody = document.getElementById('viewerModalBody');
  const viewerToast = document.getElementById('viewerToast');

  function renderSpiral() {
    const frag = document.createDocumentFragment();
    for (let i = 0; i < 20; i++) {
      const unit = document.createElement('div');
      unit.className = 'spiral-unit';
      unit.innerHTML = `<span class="spiral-punch l"></span><span class="spiral-loop"></span><span class="spiral-punch r"></span>`;
      frag.appendChild(unit);
    }
    centerSpiralSpine.appendChild(frag);
  }

  function renderQuestionsLeftPage() {
    questionsList.innerHTML = '';
    const frag = document.createDocumentFragment();
    QUESTIONS.forEach((q) => {
      const el = document.createElement('article');
      el.className = `q-item ${q.num === state.activeQ ? 'active' : ''}`;
      el.dataset.q = String(q.num);
      el.innerHTML = `
        <div class="q-item-top">
          <span class="q-num">Q${q.num}.</span>
          <span class="q-marks">${q.marks}</span>
        </div>
        <p class="q-text">${q.prompt}</p>
      `;
      frag.appendChild(el);
    });
    questionsList.appendChild(frag);
  }

  function renderSolutionRightPage() {
    const q = QUESTIONS.find((item) => item.num === state.activeQ) || QUESTIONS[0];

    solutionQuickPills.innerHTML = QUESTIONS.map(
      (item) => `<button class="sol-q-pill ${item.num === state.activeQ ? 'active' : ''}" data-q="${item.num}">Q${item.num}</button>`
    ).join('');

    const stepsHtml = q.typedSteps
      .map((step) => {
        if (step.handwritten) {
          return `
            <div class="sol-step-card">
              <div class="sol-step-label">${step.label}</div>
              <p class="sol-handwritten">${step.handwritten}</p>
            </div>
          `;
        }
        return `
          <div class="sol-step-card">
            <div class="sol-step-label">${step.label}</div>
            <p class="sol-typed">${step.text}</p>
            ${step.math ? `<div class="sol-math-box">${step.math}</div>` : ''}
          </div>
        `;
      })
      .join('');

    const diagramHtml = q.diagramSvg
      ? `
        <div class="sol-diagram-box">
          ${q.diagramSvg}
          <span class="diagram-caption">${q.diagramCaption}</span>
        </div>
      `
      : `<div class="sol-step-card"><span class="diagram-caption">✓ ${q.diagramCaption}</span></div>`;

    solutionContainer.innerHTML = `
      <h2 class="sol-question-title">Solution to Q${q.num}: ${q.prompt}</h2>
      ${stepsHtml}
      ${diagramHtml}
    `;
  }

  function syncBookmarkButton() {
    const isSaved = state.bookmarked.has(state.activeQ);
    bookmarkQuestionBtn.setAttribute('aria-pressed', String(isSaved));
    bookmarkBtnLabel.textContent = isSaved ? `Bookmarked Q${state.activeQ}` : 'Bookmark Question';
  }

  function setActiveQuestion(num) {
    state.activeQ = Math.min(8, Math.max(1, Number(num)));
    questionSlider.value = String(state.activeQ);
    activeQuestionBadge.textContent = `Q${state.activeQ} of 8`;
    renderQuestionsLeftPage();
    renderSolutionRightPage();
    syncBookmarkButton();
  }

  let toastTimer = null;
  function showToast(msg) {
    viewerToast.textContent = msg;
    viewerToast.classList.remove('hidden');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => viewerToast.classList.add('hidden'), 2600);
  }

  function openModal(eyebrow, title, html) {
    viewerModalEyebrow.textContent = eyebrow;
    viewerModalTitle.textContent = title;
    viewerModalBody.innerHTML = html;
    viewerModal.classList.remove('hidden');
  }

  // Event Listeners
  questionSlider.addEventListener('input', (e) => {
    setActiveQuestion(e.target.value);
  });

  questionsList.addEventListener('click', (e) => {
    const item = e.target.closest('.q-item');
    if (item) setActiveQuestion(item.dataset.q);
  });

  solutionQuickPills.addEventListener('click', (e) => {
    const btn = e.target.closest('.sol-q-pill');
    if (btn) setActiveQuestion(btn.dataset.q);
  });

  toggleNightModeBtn.addEventListener('click', () => {
    state.nightMode = !state.nightMode;
    document.body.classList.toggle('night-mode', state.nightMode);
    toggleNightModeBtn.setAttribute('aria-pressed', String(state.nightMode));
    document.getElementById('nightModeLabel').textContent = state.nightMode ? 'Daylight Paper' : 'Toggle Night Mode';
  });

  document.getElementById('downloadPdfBtn').addEventListener('click', () => {
    showToast('Downloading CS-501_TOC_Dec2023_Verified_Solutions.pdf...');
  });

  document.getElementById('printBtn').addEventListener('click', () => {
    window.print();
  });

  bookmarkQuestionBtn.addEventListener('click', () => {
    if (state.bookmarked.has(state.activeQ)) {
      state.bookmarked.delete(state.activeQ);
      showToast(`Removed Q${state.activeQ} from bookmarks`);
    } else {
      state.bookmarked.add(state.activeQ);
      showToast(`Bookmarked Q${state.activeQ} for quick revision`);
    }
    syncBookmarkButton();
  });

  document.getElementById('askAiBtn').addEventListener('click', () => {
    const q = QUESTIONS.find((item) => item.num === state.activeQ);
    openModal(
      'AI TUTOR · CONTEXT-AWARE',
      `Ask AI Assistant about Q${q.num}`,
      `
        <div class="ai-chat-box" id="aiChatBox">
          <div class="ai-reply">
            <strong>PYQ AI Tutor:</strong> I have loaded <em>CS-501 Q${q.num}</em>. Ask me to explain any step, edge case, or alternative proof!
          </div>
          <div class="ai-input-row">
            <input id="aiPromptInput" type="text" placeholder="e.g., Why do we transition from q₃ to q₁ on 'a'?" />
            <button id="aiSendBtn" class="primary-btn" type="button">Ask</button>
          </div>
        </div>
      `
    );

    document.getElementById('aiSendBtn').addEventListener('click', () => {
      const inp = document.getElementById('aiPromptInput');
      const text = inp.value.trim();
      if (!text) return;
      const box = document.getElementById('aiChatBox');
      const ans = document.createElement('div');
      ans.className = 'ai-reply';
      ans.innerHTML = `<strong>You:</strong> ${text}<br/><strong>Tutor:</strong> In Q${q.num}, remember to preserve the invariant at each step—check the highlighted equation box on the right page for the exact formal transition.`;
      box.insertBefore(ans, box.querySelector('.ai-input-row'));
      inp.value = '';
    });
  });

  document.getElementById('reportErrorBtn').addEventListener('click', () => {
    openModal(
      'QUALITY ASSURANCE',
      `Report Error in CS-501 · Q${state.activeQ}`,
      `
        <form id="errorForm" class="ai-chat-box">
          <textarea class="err-textarea" rows="3" required placeholder="Describe any typo in equation, diagram, or question text..."></textarea>
          <button type="submit" class="primary-btn" style="align-self:flex-start;">Submit Report</button>
        </form>
      `
    );
    document.getElementById('errorForm').addEventListener('submit', (ev) => {
      ev.preventDefault();
      viewerModal.classList.add('hidden');
      showToast(`Error report for Q${state.activeQ} logged for IIT/faculty review.`);
    });
  });

  document.getElementById('viewerModalClose').addEventListener('click', () => viewerModal.classList.add('hidden'));
  viewerModal.addEventListener('click', (e) => {
    if (e.target === viewerModal) viewerModal.classList.add('hidden');
  });

  // Init
  renderSpiral();
  setActiveQuestion(1);
})();
