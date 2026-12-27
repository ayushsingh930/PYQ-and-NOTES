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

  function saveStore(store) {
    localStorage.setItem(STORE_KEY, JSON.stringify(store));
  }

  const store = loadStore();
  const loginGate = document.getElementById('loginGate');
  const adminDashboard = document.getElementById('adminDashboard');
  const adminSessionBar = document.getElementById('adminSessionBar');
  const manageFilters = document.getElementById('manageFilters');
  const manageList = document.getElementById('manageList');
  const toast = document.getElementById('toast');
  const pdfInput = document.getElementById('pdfInput');
  const dropLabel = document.getElementById('dropLabel');

  let selectedFile = null;
  let toastTimer = null;

  function showToast(msg) {
    toast.textContent = msg;
    toast.classList.remove('hidden');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => toast.classList.add('hidden'), 2400);
  }

  function renderManage() {
    const groups = [
      ['universities', 'Univ'],
      ['courses', 'Course'],
      ['branches', 'Branch'],
      ['semesters', 'Sem']
    ];
    manageFilters.innerHTML = groups.flatMap(([key, label]) =>
      store[key].map((val, idx) =>
        `<span class="badge badge-branch" style="display:inline-flex;align-items:center;gap:6px;">
          ${label}: ${val}
          <button type="button" data-del-filter="${key}:${idx}" style="border:0;background:transparent;color:#b91c1c;cursor:pointer;font-weight:700;">×</button>
        </span>`
      )
    ).join('');

    if (store.papers.length === 0) {
      manageList.innerHTML = '<p style="font-size:12px;color:#64748b;">No papers uploaded yet.</p>';
      return;
    }

    manageList.innerHTML = store.papers.map((p) => `
      <div class="manage-row">
        <div>
          <strong>${p.code}: ${p.title} (${p.year})</strong>
          <span style="margin-left:8px;font-family:var(--font-mono);font-size:11px;color:#64748b;">[${p.examType}]</span>
        </div>
        <button class="btn-action btn-outline" data-delete="${p.id}" type="button" style="color:#b91c1c;border-color:#fecaca;">Delete</button>
      </div>
    `).join('');
  }

  document.getElementById('loginForm').addEventListener('submit', (e) => {
    e.preventDefault();
    const u = document.getElementById('loginUser').value.trim();
    const p = document.getElementById('loginPass').value;
    if (u === 'admin' && p === 'rgpv@2026') {
      loginGate.classList.add('hidden');
      adminDashboard.classList.remove('hidden');
      adminSessionBar.classList.remove('hidden');
      renderManage();
    } else {
      showToast('Invalid credentials');
    }
  });

  document.getElementById('logoutBtn').addEventListener('click', () => {
    adminDashboard.classList.add('hidden');
    adminSessionBar.classList.add('hidden');
    loginGate.classList.remove('hidden');
  });

  document.getElementById('hierarchyForm').addEventListener('submit', (e) => {
    e.preventDefault();
    const addUnique = (arr, val) => {
      const v = val.trim();
      if (v && !arr.includes(v)) arr.push(v);
    };
    addUnique(store.universities, document.getElementById('hUniv').value);
    addUnique(store.courses, document.getElementById('hCourse').value);
    addUnique(store.branches, document.getElementById('hBranch').value);
    addUnique(store.semesters, document.getElementById('hSem').value);
    saveStore(store);
    renderManage();
    e.target.reset();
    showToast('Filters updated');
  });

  pdfInput.addEventListener('change', (e) => {
    if (e.target.files.length > 0) {
      selectedFile = e.target.files[0];
      dropLabel.textContent = `Selected: ${selectedFile.name}`;
    }
  });

  document.getElementById('uploadForm').addEventListener('submit', (e) => {
    e.preventDefault();
    if (!selectedFile) {
      showToast('Please select a PDF file');
      return;
    }
    const reader = new FileReader();
    reader.onload = () => {
      const univ = document.getElementById('uUniv').value.trim();
      const course = document.getElementById('uCourse').value.trim();
      const branch = document.getElementById('uBranch').value.trim();
      const semester = document.getElementById('uSem').value.trim();
      if (univ && !store.universities.includes(univ)) store.universities.push(univ);
      if (course && !store.courses.includes(course)) store.courses.push(course);
      if (branch && !store.branches.includes(branch)) store.branches.push(branch);
      if (semester && !store.semesters.includes(semester)) store.semesters.push(semester);

      store.papers.unshift({
        id: String(Date.now()),
        code: document.getElementById('uCode').value.trim().toUpperCase(),
        title: document.getElementById('uTitle').value.trim(),
        year: document.getElementById('uYear').value.trim(),
        examType: document.getElementById('uExam').value.trim(),
        university: univ,
        course,
        branch,
        semester,
        pdfDataUrl: reader.result
      });
      saveStore(store);
      renderManage();
      e.target.reset();
      selectedFile = null;
      dropLabel.textContent = 'Select or drop Question Paper PDF';
      showToast('Paper uploaded');
    };
    reader.readAsDataURL(selectedFile);
  });

  manageFilters.addEventListener('click', (e) => {
    const token = e.target.dataset.delFilter;
    if (!token) return;
    const [key, idx] = token.split(':');
    store[key].splice(Number(idx), 1);
    saveStore(store);
    renderManage();
  });

  manageList.addEventListener('click', (e) => {
    const id = e.target.dataset.delete;
    if (!id) return;
    const idx = store.papers.findIndex((p) => p.id === id);
    if (idx !== -1) {
      store.papers.splice(idx, 1);
      saveStore(store);
      renderManage();
      showToast('Paper deleted');
    }
  });
})();
