(() => {
  const papers = [
    { id: 'cs-501', code: 'CS-501', subject: 'Theory of Computation', session: 'Dec 2023', examType: 'End-Sem' },
    { id: 'cs-402', code: 'CS-402', subject: 'Analysis & Design of Algorithms', session: 'June 2024', examType: 'End-Sem' },
    { id: 'ec-303', code: 'EC-303', subject: 'Digital Electronics', session: 'Dec 2023', examType: 'End-Sem' },
    { id: 'cs-801', code: 'CS-801', subject: 'Internet of Things', session: 'May 2024', examType: 'End-Sem' }
  ];

  const loginGate = document.getElementById('loginGate');
  const adminDashboard = document.getElementById('adminDashboard');
  const adminSessionBar = document.getElementById('adminSessionBar');
  const manageList = document.getElementById('manageList');
  const toast = document.getElementById('toast');
  const dropZone = document.getElementById('dropZone');
  const pdfInput = document.getElementById('pdfInput');
  const dropLabel = document.getElementById('dropLabel');
  const progressWrap = document.getElementById('progressWrap');
  const progressFill = document.getElementById('progressFill');

  let selectedFile = null;
  let toastTimer = null;

  function showToast(msg) {
    toast.textContent = msg;
    toast.classList.remove('hidden');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => toast.classList.add('hidden'), 2600);
  }

  function renderManageList() {
    manageList.innerHTML = papers.map((p) => `
      <div class="manage-row">
        <div>
          <strong>${p.code}: ${p.subject} (${p.session})</strong>
          <span style="margin-left:8px;font-family:var(--font-mono);font-size:11px;color:#64748b;">[${p.examType}]</span>
        </div>
        <button class="btn-action btn-ghost" data-delete="${p.id}" type="button" style="color:#b91c1c;">Delete</button>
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
      renderManageList();
      showToast('Signed in as Admin');
    } else {
      showToast('Invalid credentials (use admin / rgpv@2026)');
    }
  });

  document.getElementById('logoutBtn').addEventListener('click', () => {
    adminDashboard.classList.add('hidden');
    adminSessionBar.classList.add('hidden');
    loginGate.classList.remove('hidden');
  });

  document.getElementById('hierarchyForm').addEventListener('submit', (e) => {
    e.preventDefault();
    const code = document.getElementById('hCode').value.trim().toUpperCase();
    const name = document.getElementById('hName').value.trim();
    showToast(`Saved ${code}: ${name} to archive`);
    e.target.reset();
  });

  dropZone.addEventListener('dragover', (e) => {
    e.preventDefault();
    dropZone.classList.add('dragover');
  });
  dropZone.addEventListener('dragleave', () => dropZone.classList.remove('dragover'));
  dropZone.addEventListener('drop', (e) => {
    e.preventDefault();
    dropZone.classList.remove('dragover');
    if (e.dataTransfer.files.length > 0) {
      selectedFile = e.dataTransfer.files[0];
      dropLabel.textContent = `Selected: ${selectedFile.name}`;
    }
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
      showToast('Please select or drop a PDF file first.');
      return;
    }
    progressWrap.classList.remove('hidden');
    progressFill.style.width = '40%';
    setTimeout(() => { progressFill.style.width = '100%'; }, 180);

    const code = document.getElementById('uCode').value.trim().toUpperCase();
    const session = document.getElementById('uSession').value.trim();
    papers.unshift({
      id: `${code.toLowerCase()}-${Date.now()}`,
      code,
      subject: selectedFile.name.replace(/\.pdf$/i, ''),
      session,
      examType: 'End-Sem'
    });
    renderManageList();
    showToast(`Uploaded ${selectedFile.name} for ${code}`);
  });

  manageList.addEventListener('click', (e) => {
    const deleteId = e.target.dataset.delete;
    if (deleteId) {
      const idx = papers.findIndex((x) => x.id === deleteId);
      if (idx !== -1) {
        const removed = papers.splice(idx, 1)[0];
        renderManageList();
        showToast(`Deleted ${removed.code}`);
      }
    }
  });
})();
