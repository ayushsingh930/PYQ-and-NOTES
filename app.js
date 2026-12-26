(() => {
  const PYQ_DATA = [
    {
      id: 'cs-501-dec-2023',
      code: 'CS-501',
      title: 'Theory of Computation',
      session: 'Dec 2023',
      branch: 'CS',
      branchBadge: 'CSE',
      semester: '5th',
      semBadge: 'B.Tech 5th Sem',
      university: 'RGPV',
      examType: 'End-Sem',
      pages: 4,
      marks: 70,
      saved: true,
      handwrittenSolution: [
        'Q1(a) Construct DFA over Σ = {a, b} accepting strings ending with "abb":',
        'States Q = {q0, q1, q2, q3}, Start = q0, Accept = {q3}.',
        'δ(q0, a) = q1, δ(q0, b) = q0 | δ(q1, a) = q1, δ(q1, b) = q2',
        'δ(q2, a) = q1, δ(q2, b) = q3 | δ(q3, a) = q1, δ(q3, b) = q0.',
        'Q2(b) Pumping Lemma for L = {a^n b^n | n ≥ 0}: Assume L is regular with pumping length p. Pick s = a^p b^p; any y ∈ a^+ shifts |a| > |b| when pumped (i=2), contradiction.'
      ],
      quickNotes: [
        'Chomsky Hierarchy: Type-3 (Regular/FA) ⊂ Type-2 (CFL/PDA) ⊂ Type-1 (CSL/LBA) ⊂ Type-0 (RE/TM).',
        'Myhill-Nerode Theorem: Minimum DFA states = number of equivalence classes of R_L.',
        'Decidability: Halting problem is Recursively Enumerable (RE) but NOT recursive (undecidable).'
      ]
    },
    {
      id: 'cs-402-june-2024',
      code: 'CS-402',
      title: 'Analysis & Design of Algorithms',
      session: 'June 2024',
      branch: 'CS',
      branchBadge: 'CSE',
      semester: '4th',
      semBadge: 'B.Tech 4th Sem',
      university: 'RGPV',
      examType: 'End-Sem',
      pages: 5,
      marks: 70,
      saved: true,
      handwrittenSolution: [
        'Q1(b) Solve T(n) = 2T(n/2) + n log n using Master Theorem / Recursion Tree:',
        'Here a = 2, b = 2 ⇒ n^(log_b a) = n^1. Since f(n) = n log n = Θ(n^1 log^1 n),',
        'By Extended Master Theorem (Case 2, k = 1): T(n) = Θ(n log² n).',
        'Q3(a) 0/1 Knapsack DP Recurrence: dp[i][w] = max(dp[i-1][w], val[i] + dp[i-1][w - wt[i]]) if wt[i] ≤ w.'
      ],
      quickNotes: [
        'Dijkstra (Binary Heap): O((V + E) log V) — fails on negative weight edges.',
        'Bellman-Ford: O(VE) — detects negative weight cycles.',
        'Strassen’s Matrix Multiplication: 7 multiplications ⇒ T(n) = O(n^2.807).'
      ]
    },
    {
      id: 'ec-303-dec-2023',
      code: 'EC-303',
      title: 'Digital Electronics',
      session: 'Dec 2023',
      branch: 'EC',
      branchBadge: 'ECE',
      semester: '3rd',
      semBadge: 'B.Tech 3rd Sem',
      university: 'RGPV',
      examType: 'End-Sem',
      pages: 4,
      marks: 70,
      saved: false,
      handwrittenSolution: [
        'Q1(a) Minimize F(A,B,C,D) = Σm(0,1,2,5,8,9,10) using 4-variable K-Map:',
        'Quad 1 (m0,m1,m8,m9) ⇒ B\'C\' | Quad 2 (m0,m2,m8,m10) ⇒ B\'D\' | Pair (m1,m5) ⇒ A\'C\'D.',
        'Minimal SOP: F = B\'C\' + B\'D\' + A\'C\'D.',
        'Q4(b) JK Flip-Flop Excitation Table: 0→0 (0,X), 0→1 (1,X), 1→0 (X,1), 1→1 (X,0).'
      ],
      quickNotes: [
        'Universal Gates: NAND & NOR can realize any Boolean function.',
        'Mod-N Counter requires ⌈log2 N⌉ flip-flops; Johnson counter with n FFs has 2n states.',
        'Setup time (t_su) & Hold time (t_h): Data must be stable before and after clock edge.'
      ]
    },
    {
      id: 'cs-502-mid-2024',
      code: 'CS-502',
      title: 'Database Management Systems',
      session: 'Oct 2024',
      branch: 'CS',
      branchBadge: 'CSE',
      semester: '5th',
      semBadge: 'B.Tech 5th Sem',
      university: 'RGPV',
      examType: 'Mid-Sem',
      pages: 2,
      marks: 20,
      saved: false,
      handwrittenSolution: [
        'Q1. Prove BCNF is strictly stronger than 3NF:',
        'In BCNF, for every non-trivial FD X → Y, X must be a superkey.',
        '3NF additionally permits Y to be a prime attribute even if X is not a superkey.'
      ],
      quickNotes: [
        'ACID Properties: Atomicity, Consistency, Isolation, Durability.',
        'Conflict Serializability: Check for cycles in the precedence (serialization) graph.'
      ]
    },
    {
      id: 'it-601-gate-2024',
      code: 'IT-601',
      title: 'Computer Networks',
      session: 'May 2024',
      branch: 'IT',
      branchBadge: 'IT',
      semester: '6th',
      semBadge: 'B.Tech 6th Sem',
      university: 'RGPV',
      examType: 'Gate-level',
      pages: 6,
      marks: 100,
      saved: false,
      handwrittenSolution: [
        'Q2. Stop-and-Wait Efficiency η = 1 / (1 + 2a), where a = T_prop / T_trans.',
        'For 1 Gbps link, 1000-byte frame, d = 20 km, v = 2×10^8 m/s:',
        'T_trans = 8000 / 10^9 = 8 μs; T_prop = 20000 / (2×10^8) = 100 μs ⇒ a = 12.5 ⇒ η = 1/26 ≈ 3.85%.'
      ],
      quickNotes: [
        'Subnetting: /26 mask = 255.255.255.192 ⇒ 64 total IPs, 62 usable hosts.',
        'TCP Congestion Control: Slow Start (exponential) → Congestion Avoidance (linear).'
      ]
    },
    {
      id: 'me-401-dec-2023',
      code: 'ME-401',
      title: 'Engineering Thermodynamics',
      session: 'Dec 2023',
      branch: 'ME',
      branchBadge: 'ME',
      semester: '4th',
      semBadge: 'B.Tech 4th Sem',
      university: 'RGPV',
      examType: 'End-Sem',
      pages: 4,
      marks: 70,
      saved: false,
      handwrittenSolution: [
        'Q1(a) Steady Flow Energy Equation (SFEE): h1 + V1²/2 + gZ1 + q = h2 + V2²/2 + gZ2 + w.',
        'For an adiabatic nozzle (q = 0, w = 0, ΔZ ≈ 0): V2 = √(V1² + 2(h1 - h2)).'
      ],
      quickNotes: [
        'Carnot Efficiency: η_max = 1 - T_L / T_H (temperatures in Kelvin).',
        'Clausius Inequality: ∮ (δQ / T) ≤ 0 for any thermodynamic cycle.'
      ]
    }
  ];

  const state = {
    branch: 'ALL',
    semester: 'ALL',
    examType: 'ALL',
    search: '',
    nav: 'home'
  };

  // DOM Elements
  const spiralSpine = document.getElementById('spiralSpine');
  const pyqList = document.getElementById('pyqList');
  const emptyState = document.getElementById('emptyState');
  const searchInput = document.getElementById('searchInput');
  const paperCountValue = document.getElementById('paperCountValue');
  const savedCountBadge = document.getElementById('savedCountBadge');
  const activeViewLabel = document.getElementById('activeViewLabel');
  const activeFilterSummary = document.getElementById('activeFilterSummary');
  const pageMainTitle = document.getElementById('pageMainTitle');

  const modalOverlay = document.getElementById('modalOverlay');
  const modalEyebrow = document.getElementById('modalEyebrow');
  const modalTitle = document.getElementById('modalTitle');
  const modalBody = document.getElementById('modalBody');
  const modalCloseBtn = document.getElementById('modalCloseBtn');
  const toastEl = document.getElementById('toast');

  // Render metallic twin-wire spiral rings
  function renderSpiralRings() {
    const ringCount = 19;
    const frag = document.createDocumentFragment();
    for (let i = 0; i < ringCount; i++) {
      const unit = document.createElement('div');
      unit.className = 'spiral-ring-unit';
      unit.innerHTML = `
        <span class="spiral-hole left"></span>
        <span class="spiral-wire"></span>
        <span class="spiral-hole right"></span>
      `;
      frag.appendChild(unit);
    }
    spiralSpine.appendChild(frag);
  }

  function getFilteredPapers() {
    return PYQ_DATA.filter((item) => {
      if (state.nav === 'saved' && !item.saved) return false;
      if (state.branch !== 'ALL' && item.branch !== state.branch) return false;
      if (state.semester !== 'ALL' && item.semester !== state.semester) return false;
      if (state.examType !== 'ALL' && item.examType !== state.examType) return false;
      if (state.search.trim()) {
        const q = state.search.trim().toLowerCase();
        const hay = `${item.code} ${item.title} ${item.session} ${item.branchBadge} ${item.examType}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });
  }

  function updateHeaderSummary(count) {
    paperCountValue.textContent = String(count);
    savedCountBadge.textContent = String(PYQ_DATA.filter((p) => p.saved).length);

    const branchText = state.branch === 'ALL' ? 'All Branches' : `${state.branch} Branch`;
    const semText = state.semester === 'ALL' ? 'All Semesters' : `${state.semester} Sem`;
    const examText = state.examType === 'ALL' ? '' : ` · ${state.examType}`;
    activeFilterSummary.textContent = `${branchText} · ${semText}${examText}`;

    const navTitles = {
      home: ['RGPV Archive', 'Previous Year Question Papers'],
      universities: ['All Universities', 'RGPV Bhopal & Partner Technical Universities'],
      courses: ['B.Tech Courses', 'Subject-Wise Engineering Question Bank'],
      syllabus: ['Syllabus Tracker', 'RGPV CBCS Unit-Wise Progress'],
      saved: ['Saved Papers', 'Bookmarked Question Papers & Solutions'],
      profile: ['Student Profile', 'Ayush Singh · B.Tech CSE (RGPV Bhopal)']
    };
    const [crumb, title] = navTitles[state.nav] || navTitles.home;
    activeViewLabel.textContent = crumb;
    pageMainTitle.textContent = title;
  }

  function renderPapers() {
    const items = getFilteredPapers();
    updateHeaderSummary(items.length);
    pyqList.innerHTML = '';

    if (items.length === 0) {
      emptyState.classList.remove('hidden');
      return;
    }
    emptyState.classList.add('hidden');

    const frag = document.createDocumentFragment();
    items.forEach((paper) => {
      const card = document.createElement('article');
      card.className = 'pyq-card';
      card.setAttribute('role', 'listitem');
      card.innerHTML = `
        <div class="pyq-subject-col">
          <div class="pyq-title-row">
            <h3 class="pyq-title">${paper.code}: ${paper.title} (${paper.session})</h3>
            <button
              class="bookmark-btn ${paper.saved ? 'saved' : ''}"
              data-action="bookmark"
              data-id="${paper.id}"
              title="${paper.saved ? 'Remove from Saved Papers' : 'Save Paper'}"
              aria-label="Bookmark ${paper.code}"
            >
              <svg width="15" height="15" viewBox="0 0 24 24" fill="${paper.saved ? 'currentColor' : 'none'}" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z"/>
              </svg>
            </button>
          </div>
          <div class="pyq-meta-sub">
            <span class="pyq-exam-tag">${paper.examType}</span>
            <span>•</span>
            <span>${paper.marks} Marks</span>
            <span>•</span>
            <span>${paper.pages} Pages PDF</span>
          </div>
        </div>

        <div class="pyq-badges-col">
          <span class="badge badge-sem">${paper.semBadge}</span>
          <span class="badge badge-branch">${paper.branchBadge}</span>
          <span class="badge badge-uni">${paper.university}</span>
        </div>

        <div class="pyq-actions-col">
          <button class="btn-action btn-primary" data-action="download" data-id="${paper.id}">
            Download PDF
          </button>
          <button class="btn-action btn-secondary" data-action="solution" data-id="${paper.id}">
            View Hand-written Solution
          </button>
          <button class="btn-action btn-ghost" data-action="notes" data-id="${paper.id}">
            Quick Notes
          </button>
        </div>
      `;
      frag.appendChild(card);
    });

    pyqList.appendChild(frag);
  }

  let toastTimer = null;
  function showToast(message) {
    toastEl.textContent = message;
    toastEl.classList.remove('hidden');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toastEl.classList.add('hidden');
    }, 2800);
  }

  function openModal(eyebrow, title, htmlContent) {
    modalEyebrow.textContent = eyebrow;
    modalTitle.textContent = title;
    modalBody.innerHTML = htmlContent;
    modalOverlay.classList.remove('hidden');
  }

  function closeModal() {
    modalOverlay.classList.add('hidden');
  }

  function handleCardAction(action, id) {
    const paper = PYQ_DATA.find((p) => p.id === id);
    if (!paper) return;

    if (action === 'bookmark') {
      paper.saved = !paper.saved;
      renderPapers();
      showToast(paper.saved ? `Saved ${paper.code} to Saved Papers` : `Removed ${paper.code} from Saved Papers`);
      return;
    }

    if (action === 'download') {
      showToast(`Preparing ${paper.code}_${paper.session.replace(/\s+/g, '_')}_RGPV.pdf (${paper.pages} pages)...`);
      openModal(
        'VERIFIED PDF ARCHIVE · RGPV BHOPAL',
        `${paper.code}: ${paper.title} (${paper.session})`,
        `
          <p style="margin-bottom:12px;"><strong>Paper Code:</strong> ${paper.code} &nbsp;|&nbsp; <strong>Branch:</strong> ${paper.branchBadge} &nbsp;|&nbsp; <strong>Semester:</strong> ${paper.semBadge}</p>
          <p style="margin-bottom:14px;"><strong>Examination:</strong> ${paper.examType} (${paper.marks} Marks, ${paper.pages} Pages, High-Resolution Scan)</p>
          <div style="padding:14px; border:1px dashed #94A3B8; border-radius:8px; background:#FFFFFF;">
            <p style="font-family:var(--font-mono); font-size:12px; color:#334155;">
              ✓ Clean OCR-indexed PDF ready for offline study.<br/>
              ✓ Includes official RGPV marking scheme &amp; section-wise weightage.
            </p>
          </div>
        `
      );
      return;
    }

    if (action === 'solution') {
      if (paper.id === 'cs-501-dec-2023') {
        window.location.href = 'viewer.html';
        return;
      }
      const lines = paper.handwrittenSolution.map((l) => `<p>${l}</p>`).join('');
      openModal(
        '100% VERIFIED HAND-WRITTEN SOLUTION',
        `${paper.code}: ${paper.title} (${paper.session})`,
        `
          <div class="handwritten-sheet">
            <h4>VERIFIED BY RGPV TOPPERS &amp; FACULTY PANEL</h4>
            ${lines}
          </div>
        `
      );
      return;
    }

    if (action === 'notes') {
      const bullets = paper.quickNotes.map((n) => `<li>${n}</li>`).join('');
      openModal(
        'QUICK REVISION NOTES & FORMULAS',
        `${paper.code}: ${paper.title}`,
        `<ul class="notes-list">${bullets}</ul>`
      );
    }
  }

  function resetAllFilters() {
    state.branch = 'ALL';
    state.semester = 'ALL';
    state.examType = 'ALL';
    state.search = '';
    state.nav = 'home';
    searchInput.value = '';

    document.querySelectorAll('.branch-pill').forEach((b) => b.classList.toggle('active', b.dataset.branch === 'ALL'));
    document.querySelectorAll('.sem-pill').forEach((b) => b.classList.toggle('active', b.dataset.sem === 'ALL'));
    document.querySelectorAll('.exam-pill').forEach((b) => b.classList.toggle('active', b.dataset.exam === 'ALL'));
    document.querySelectorAll('.nav-tab').forEach((b) => b.classList.toggle('active', b.dataset.nav === 'home'));

    renderPapers();
  }

  // Event Listeners
  document.getElementById('branchSelector').addEventListener('click', (e) => {
    const btn = e.target.closest('.branch-pill');
    if (!btn) return;
    state.branch = btn.dataset.branch;
    document.querySelectorAll('.branch-pill').forEach((b) => b.classList.toggle('active', b === btn));
    renderPapers();
  });

  document.getElementById('semesterSelector').addEventListener('click', (e) => {
    const btn = e.target.closest('.sem-pill');
    if (!btn) return;
    state.semester = btn.dataset.sem;
    document.querySelectorAll('.sem-pill').forEach((b) => b.classList.toggle('active', b === btn));
    renderPapers();
  });

  document.getElementById('examTypeSelector').addEventListener('click', (e) => {
    const btn = e.target.closest('.exam-pill');
    if (!btn) return;
    state.examType = btn.dataset.exam;
    document.querySelectorAll('.exam-pill').forEach((b) => b.classList.toggle('active', b === btn));
    renderPapers();
  });

  document.querySelector('.nav-tabs').addEventListener('click', (e) => {
    const btn = e.target.closest('.nav-tab');
    if (!btn) return;
    const nav = btn.dataset.nav;
    state.nav = nav;
    document.querySelectorAll('.nav-tab').forEach((b) => b.classList.toggle('active', b === btn));

    if (nav === 'syllabus') {
      openSyllabusModal();
    } else if (nav === 'profile') {
      openModal(
        'STUDENT PROFILE',
        'Ayush Singh · RGPV Bhopal (M.P.)',
        `
          <p><strong>Enrollment:</strong> 0101CS221045 &nbsp;|&nbsp; <strong>Branch:</strong> Computer Science &amp; Engineering (5th Sem)</p>
          <p style="margin-top:8px;"><strong>Saved Papers:</strong> ${PYQ_DATA.filter((p) => p.saved).length} &nbsp;|&nbsp; <strong>Syllabus Completed:</strong> 68%</p>
        `
      );
    }
    renderPapers();
  });

  pyqList.addEventListener('click', (e) => {
    const btn = e.target.closest('[data-action]');
    if (!btn) return;
    handleCardAction(btn.dataset.action, btn.dataset.id);
  });

  searchInput.addEventListener('input', (e) => {
    state.search = e.target.value;
    renderPapers();
  });

  // Keyboard shortcut '/' to focus search
  document.addEventListener('keydown', (e) => {
    if (e.key === '/' && document.activeElement !== searchInput && modalOverlay.classList.contains('hidden')) {
      e.preventDefault();
      searchInput.focus();
    } else if (e.key === 'Escape' && !modalOverlay.classList.contains('hidden')) {
      closeModal();
    }
  });

  document.getElementById('resetFiltersBtn').addEventListener('click', resetAllFilters);
  document.getElementById('emptyResetBtn').addEventListener('click', resetAllFilters);

  function openSyllabusModal() {
    openModal(
      'RGPV CBCS SYLLABUS TRACKER',
      'B.Tech 5th Semester · Progress Overview (68%)',
      `
        <ul class="notes-list">
          <li><strong>CS-501 Theory of Computation:</strong> 4 / 5 Units Completed (80%)</li>
          <li><strong>CS-502 Database Management Systems:</strong> 4 / 5 Units Completed (80%)</li>
          <li><strong>CS-503 Data Analytics:</strong> 3 / 5 Units Completed (60%)</li>
          <li><strong>CS-504 Internet &amp; Web Technology:</strong> 3 / 5 Units Completed (60%)</li>
        </ul>
      `
    );
  }

  document.getElementById('openSyllabusTrackerBtn').addEventListener('click', openSyllabusModal);

  document.getElementById('requestPaperBtn').addEventListener('click', () => {
    openModal(
      'REQUEST MISSING QUESTION PAPER',
      'Submit an RGPV Paper Request',
      `
        <form id="requestPaperForm" class="request-form">
          <label>
            Subject Code &amp; Name
            <input type="text" required placeholder="e.g., CS-602 Computer Graphics" />
          </label>
          <label>
            Branch &amp; Semester
            <select>
              <option>CSE · 5th Sem</option>
              <option>CSE · 4th Sem</option>
              <option>ECE · 3rd Sem</option>
              <option>IT · 6th Sem</option>
              <option>ME · 4th Sem</option>
            </select>
          </label>
          <label>
            Exam Session / Year
            <input type="text" required placeholder="e.g., Dec 2024 End-Sem" />
          </label>
          <button type="submit" class="btn-action btn-primary" style="align-self:flex-start; margin-top:4px;">Submit Request</button>
        </form>
      `
    );

    const form = document.getElementById('requestPaperForm');
    form.addEventListener('submit', (ev) => {
      ev.preventDefault();
      closeModal();
      showToast('Paper request submitted! Our RGPV verification team will upload it within 24 hours.');
    });
  });

  modalCloseBtn.addEventListener('click', closeModal);
  modalOverlay.addEventListener('click', (e) => {
    if (e.target === modalOverlay) closeModal();
  });

  // Initialize
  renderSpiralRings();
  renderPapers();
})();
