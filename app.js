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
      saved: true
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
      saved: true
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
      saved: false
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
      saved: false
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
      saved: false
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
      saved: false
    }
  ];

  const state = {
    branch: 'ALL',
    semester: 'ALL',
    examType: 'ALL',
    search: '',
    nav: 'home'
  };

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
      saved: ['Saved Papers', 'Bookmarked Question Papers'],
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
            <span class="pyq-code-badge">${paper.code}</span>
            <h3 class="pyq-title">${paper.title}</h3>
            <button
              class="bookmark-btn ${paper.saved ? 'saved' : ''}"
              data-action="bookmark"
              data-id="${paper.id}"
              title="${paper.saved ? 'Remove from Saved Papers' : 'Save Paper'}"
              aria-label="Bookmark ${paper.code}"
            >
              <svg width="14" height="14" viewBox="0 0 24 24" fill="${paper.saved ? 'currentColor' : 'none'}" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z"/>
              </svg>
            </button>
          </div>
          <div class="pyq-meta-sub">
            <span class="pyq-year-pill">${paper.session}</span>
            <span class="pyq-exam-tag">${paper.examType}</span>
            <span>·</span>
            <span>${paper.marks} Marks</span>
            <span>·</span>
            <span>${paper.pages} Pages</span>
          </div>
        </div>

        <div class="pyq-badges-col">
          <span class="badge badge-sem">${paper.semBadge}</span>
          <span class="badge badge-branch">${paper.branchBadge}</span>
          <span class="badge badge-uni">${paper.university}</span>
        </div>

        <div class="pyq-actions-col">
          <button class="btn-action btn-primary" data-action="view" data-id="${paper.id}">
            View Paper
          </button>
          <button class="btn-action btn-outline" data-action="download" data-id="${paper.id}">
            Download Paper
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

    if (action === 'view') {
      window.location.href = `viewer.html?paper=${encodeURIComponent(paper.code)}`;
      return;
    }

    if (action === 'download') {
      showToast(`Downloading ${paper.code}_${paper.session.replace(/\s+/g, '_')}_RGPV.pdf (${paper.pages} pages)...`);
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

  const mobileFilterToggle = document.getElementById('mobileFilterToggle');
  const sidebarCollapsible = document.getElementById('sidebarCollapsible');
  if (mobileFilterToggle && sidebarCollapsible) {
    mobileFilterToggle.addEventListener('click', () => {
      const collapsed = sidebarCollapsible.classList.toggle('is-collapsed');
      mobileFilterToggle.setAttribute('aria-expanded', String(!collapsed));
    });
  }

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
      showToast('Paper request submitted! Our RGPV team will upload it within 24 hours.');
    });
  });

  modalCloseBtn.addEventListener('click', closeModal);
  modalOverlay.addEventListener('click', (e) => {
    if (e.target === modalOverlay) closeModal();
  });

  renderSpiralRings();
  renderPapers();
})();
