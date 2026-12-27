(() => {
  const STORE_KEY = 'pyq_notebook_store_v1';

  function loadStore() {
    try {
      const raw = localStorage.getItem(STORE_KEY);
      if (raw) {
        const parsed = JSON.parse(raw);
        return {
          universities: Array.isArray(parsed.universities) ? parsed.universities : [],
          courses: Array.isArray(parsed.courses) ? parsed.courses : [],
          branches: Array.isArray(parsed.branches) ? parsed.branches : [],
          semesters: Array.isArray(parsed.semesters) ? parsed.semesters : [],
          papers: Array.isArray(parsed.papers) ? parsed.papers : []
        };
      }
    } catch (_) {}
    return { universities: [], courses: [], branches: [], semesters: [], papers: [] };
  }

  const store = loadStore();
  const state = { univ: '', course: '', branch: '', sem: '', search: '' };

  const spiralSpine = document.getElementById('spiralSpine');
  const univSelect = document.getElementById('univSelect');
  const courseSelect = document.getElementById('courseSelect');
  const branchSelect = document.getElementById('branchSelect');
  const semSelect = document.getElementById('semSelect');
  const pyqList = document.getElementById('pyqList');
  const emptyState = document.getElementById('emptyState');
  const searchInput = document.getElementById('searchInput');
  const paperCountValue = document.getElementById('paperCountValue');
  const activeFilterSummary = document.getElementById('activeFilterSummary');
  const activeUnivSubtitle = document.getElementById('activeUnivSubtitle');

  function renderSpiralRings() {
    const frag = document.createDocumentFragment();
    for (let i = 0; i < 19; i++) {
      const unit = document.createElement('div');
      unit.className = 'spiral-ring-unit';
      unit.innerHTML = `<span class="spiral-hole left"></span><span class="spiral-wire"></span><span class="spiral-hole right"></span>`;
      frag.appendChild(unit);
    }
    spiralSpine.appendChild(frag);
  }

  function populateSelect(el, items, defaultLabel) {
    el.innerHTML = `<option value="">${defaultLabel}</option>` +
      items.map((v) => `<option value="${v}">${v}</option>`).join('');
  }

  function populateFilters() {
    populateSelect(univSelect, store.universities, 'All Universities');
    populateSelect(courseSelect, store.courses, 'All Courses');
    populateSelect(branchSelect, store.branches, 'All Branches');
    populateSelect(semSelect, store.semesters, 'All Semesters');
  }

  function getFilteredPapers() {
    return store.papers.filter((p) => {
      if (state.univ && p.university !== state.univ) return false;
      if (state.course && p.course !== state.course) return false;
      if (state.branch && p.branch !== state.branch) return false;
      if (state.sem && p.semester !== state.sem) return false;
      if (state.search.trim()) {
        const q = state.search.trim().toLowerCase();
        const hay = `${p.code} ${p.title} ${p.year} ${p.examType} ${p.university} ${p.branch}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });
  }

  function renderPapers() {
    const items = getFilteredPapers();
    paperCountValue.textContent = String(items.length);
    activeUnivSubtitle.textContent = state.univ || 'All Universities';
    activeFilterSummary.textContent = `${state.univ || 'All Universities'} · ${state.course || 'All Courses'}`;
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
          </div>
          <div class="pyq-meta-sub">
            <span class="pyq-year-pill">${paper.year}</span>
            <span class="pyq-exam-tag">${paper.examType}</span>
          </div>
        </div>
        <div class="pyq-badges-col">
          ${paper.semester ? `<span class="badge badge-sem">${paper.semester}</span>` : ''}
          ${paper.branch ? `<span class="badge badge-branch">${paper.branch}</span>` : ''}
          ${paper.university ? `<span class="badge badge-uni">${paper.university}</span>` : ''}
        </div>
        <div class="pyq-actions-col">
          <a class="btn-action btn-primary" style="text-decoration:none;" href="viewer.html?id=${encodeURIComponent(paper.id)}">View Paper</a>
          <button class="btn-action btn-outline" data-download="${paper.id}" type="button">Download Paper</button>
        </div>
      `;
      frag.appendChild(card);
    });
    pyqList.appendChild(frag);
  }

  pyqList.addEventListener('click', (e) => {
    const id = e.target.dataset.download;
    if (!id) return;
    const paper = store.papers.find((p) => p.id === id);
    if (!paper || !paper.pdfDataUrl) return;
    const a = document.createElement('a');
    a.href = paper.pdfDataUrl;
    a.download = `${paper.code}_${paper.year}.pdf`;
    a.click();
  });

  univSelect.addEventListener('change', (e) => { state.univ = e.target.value; renderPapers(); });
  courseSelect.addEventListener('change', (e) => { state.course = e.target.value; renderPapers(); });
  branchSelect.addEventListener('change', (e) => { state.branch = e.target.value; renderPapers(); });
  semSelect.addEventListener('change', (e) => { state.sem = e.target.value; renderPapers(); });
  searchInput.addEventListener('input', (e) => { state.search = e.target.value; renderPapers(); });

  document.getElementById('resetFiltersBtn').addEventListener('click', () => {
    state.univ = ''; state.course = ''; state.branch = ''; state.sem = ''; state.search = '';
    univSelect.value = ''; courseSelect.value = ''; branchSelect.value = ''; semSelect.value = ''; searchInput.value = '';
    renderPapers();
  });

  const mobileFilterToggle = document.getElementById('mobileFilterToggle');
  const sidebarCollapsible = document.getElementById('sidebarCollapsible');
  if (mobileFilterToggle && sidebarCollapsible) {
    mobileFilterToggle.addEventListener('click', () => {
      const collapsed = sidebarCollapsible.classList.toggle('is-collapsed');
      mobileFilterToggle.setAttribute('aria-expanded', String(!collapsed));
    });
  }

  document.addEventListener('keydown', (e) => {
    if (e.key === '/' && document.activeElement !== searchInput) {
      e.preventDefault();
      searchInput.focus();
    }
  });

  renderSpiralRings();
  populateFilters();
  renderPapers();
})();
