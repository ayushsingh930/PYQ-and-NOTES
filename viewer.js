(() => {
  const PAGES = [
    [
      { num: 1, marks: '14 Marks', prompt: 'Design a Deterministic Finite Automaton (DFA) over Σ = {a, b} that accepts all strings ending with "abb". Also convert the NFA (a|b)*abb into its minimal DFA.' },
      { num: 2, marks: '14 Marks', prompt: 'State and prove the Pumping Lemma for Regular Languages. Using it, prove that L = { aⁿbⁿ | n ≥ 0 } is not regular.' }
    ],
    [
      { num: 3, marks: '14 Marks', prompt: 'Differentiate between Moore and Mealy machines. Design a Mealy machine that outputs the 2’s complement of a binary number read from LSB to MSB.' },
      { num: 4, marks: '14 Marks', prompt: 'Convert the Context-Free Grammar (CFG) into Chomsky Normal Form (CNF): S → aAbB, A → aA | a, B → bB | b.' }
    ],
    [
      { num: 5, marks: '14 Marks', prompt: 'Construct a Pushdown Automaton (PDA) accepting L = { w c wᴿ | w ∈ {a, b}* } by empty stack / final state.' },
      { num: 6, marks: '14 Marks', prompt: 'Design a Turing Machine (TM) that accepts the language L = { aⁿbⁿcⁿ | n ≥ 1 }. Show Instantaneous Descriptions for input "aabbcc".' }
    ],
    [
      { num: 7, marks: '14 Marks', prompt: 'Explain the Chomsky Hierarchy of formal languages with grammar restrictions, accepting automata, and examples for each type.' },
      { num: 8, marks: '14 Marks', prompt: 'Write short notes on: (a) Halting Problem of Turing Machines and its undecidability, (b) Post Correspondence Problem (PCP).' }
    ]
  ];

  const state = { page: 1, zoom: 100, nightMode: false };
  const questionsList = document.getElementById('questionsList');
  const pageIndicator = document.getElementById('pageIndicator');
  const folioPageLabel = document.getElementById('folioPageLabel');
  const zoomIndicator = document.getElementById('zoomIndicator');
  const pdfZoomStage = document.getElementById('pdfZoomStage');
  const viewerToast = document.getElementById('viewerToast');
  const toggleNightModeBtn = document.getElementById('toggleNightModeBtn');

  function renderPage() {
    const items = PAGES[state.page - 1] || PAGES[0];
    pageIndicator.textContent = `Page ${state.page} / ${PAGES.length}`;
    folioPageLabel.textContent = `PAGE 0${state.page} OF 0${PAGES.length} · QUESTION PAPER`;

    questionsList.innerHTML = items.map((q) => `
      <article class="q-item">
        <div class="q-item-top">
          <span class="q-num">Q${q.num}.</span>
          <span class="q-marks">${q.marks}</span>
        </div>
        <p class="q-text">${q.prompt}</p>
      </article>
    `).join('');
  }

  function applyZoom() {
    zoomIndicator.textContent = `${state.zoom}%`;
    pdfZoomStage.style.transform = `translate3d(0, 0, 0) scale(${state.zoom / 100})`;
  }

  let toastTimer = null;
  function showToast(msg) {
    viewerToast.textContent = msg;
    viewerToast.classList.remove('hidden');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => viewerToast.classList.add('hidden'), 2400);
  }

  document.getElementById('prevPageBtn').addEventListener('click', () => {
    if (state.page > 1) { state.page -= 1; renderPage(); }
  });
  document.getElementById('nextPageBtn').addEventListener('click', () => {
    if (state.page < PAGES.length) { state.page += 1; renderPage(); }
  });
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
    showToast('Downloading CS-501_Dec_2023_RGPV.pdf...');
  });
  document.getElementById('printBtn').addEventListener('click', () => window.print());

  const urlParams = new URLSearchParams(window.location.search);
  const requestedPaper = urlParams.get('paper');
  if (requestedPaper) {
    const codeEl = document.getElementById('viewerPaperCode');
    const titleEl = document.getElementById('viewerPaperTitle');
    const headingEl = document.getElementById('paperHeading');
    if (codeEl) codeEl.textContent = requestedPaper;
    if (titleEl) titleEl.textContent = 'RGPV Question Paper';
    if (headingEl) headingEl.textContent = `${requestedPaper}: RGPV Question Paper`;
  }

  renderPage();
  applyZoom();
})();
