(() => {
  const STORE_KEY = 'pyq_notebook_store_v1';
  const state = { zoom: 100, nightMode: false, paper: null };

  const pdfZoomStage = document.getElementById('pdfZoomStage');
  const zoomIndicator = document.getElementById('zoomIndicator');
  const pdfFrame = document.getElementById('pdfFrame');
  const emptyViewerNotice = document.getElementById('emptyViewerNotice');
  const viewerPaperCode = document.getElementById('viewerPaperCode');
  const viewerPaperTitle = document.getElementById('viewerPaperTitle');
  const toggleNightModeBtn = document.getElementById('toggleNightModeBtn');

  function loadPaper() {
    const id = new URLSearchParams(window.location.search).get('id');
    if (!id) return;
    try {
      const store = JSON.parse(localStorage.getItem(STORE_KEY) || '{}');
      const paper = (store.papers || []).find((p) => p.id === id);
      if (!paper) return;
      state.paper = paper;
      viewerPaperCode.textContent = paper.code;
      viewerPaperTitle.textContent = `${paper.title} (${paper.year})`;
      if (paper.pdfDataUrl) {
        pdfFrame.src = paper.pdfDataUrl;
        pdfFrame.classList.remove('hidden');
        emptyViewerNotice.classList.add('hidden');
      }
    } catch (_) {}
  }

  function applyZoom() {
    zoomIndicator.textContent = `${state.zoom}%`;
    pdfZoomStage.style.transform = `translate3d(0, 0, 0) scale(${state.zoom / 100})`;
  }

  document.getElementById('zoomOutBtn').addEventListener('click', () => {
    state.zoom = Math.max(75, state.zoom - 10);
    applyZoom();
  });
  document.getElementById('zoomInBtn').addEventListener('click', () => {
    state.zoom = Math.min(150, state.zoom + 10);
    applyZoom();
  });

  toggleNightModeBtn.addEventListener('click', () => {
    state.nightMode = !state.nightMode;
    document.body.classList.toggle('night-mode', state.nightMode);
    toggleNightModeBtn.setAttribute('aria-pressed', String(state.nightMode));
    document.getElementById('nightModeLabel').textContent = state.nightMode ? 'Daylight' : 'Night Mode';
  });

  document.getElementById('downloadPdfBtn').addEventListener('click', () => {
    if (!state.paper || !state.paper.pdfDataUrl) return;
    const a = document.createElement('a');
    a.href = state.paper.pdfDataUrl;
    a.download = `${state.paper.code}_${state.paper.year}.pdf`;
    a.click();
  });

  document.getElementById('printBtn').addEventListener('click', () => window.print());

  loadPaper();
  applyZoom();
})();
