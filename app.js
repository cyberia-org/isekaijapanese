const badge = document.getElementById("wasm-badge");

let wasm;
try {
  wasm = await import("./pkg/isekai_wasm.js");
  await wasm.default();
  if (badge) {
    badge.textContent = "Rust + WASM Active";
    badge.classList.add("active");
  }
} catch (err) {
  console.error("Rust + WASM bundle failed to load:", err);
  if (badge) badge.textContent = "WASM Required";
  throw err;
}

const syncScreenTier = () => {
  document.documentElement.dataset.screen = wasm.viewport_tier(window.innerWidth);
};
syncScreenTier();
window.addEventListener("resize", syncScreenTier);

const CATEGORIES = JSON.parse(wasm.categories_json());
const STORAGE_KEY = "isekai_japanese_study_list_v1";

let currentCategory = CATEGORIES[0] || "All";
let currentQuery = "";
let picks = [];
let quizIndex = 0;
let quizAnswered = false;
let quizScore = 0;
let quizTotal = 0;

try {
  const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) || "[]");
  if (Array.isArray(saved)) picks = saved.filter((n) => Number.isInteger(n));
} catch {
  picks = [];
}

const tabsEl = document.getElementById("tabs");
const gridEl = document.getElementById("lesson-grid");
const searchEl = document.getElementById("search");
const countEl = document.getElementById("playlist-count");
const clearBtn = document.getElementById("clear-playlist");

const quizReadingEl = document.getElementById("quiz-reading");
const quizPromptEl = document.getElementById("quiz-prompt");
const quizOptionsEl = document.getElementById("quiz-options");
const quizFeedbackEl = document.getElementById("quiz-feedback");
const quizScoreEl = document.getElementById("quiz-score");
const quizTotalEl = document.getElementById("quiz-total-answered");
const quizNextBtn = document.getElementById("quiz-next");

function savePicks() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(picks));
  } catch {
    // ignore storage errors
  }
}

function updatePlaylistBar() {
  const { count } = JSON.parse(wasm.playlist_summary_json(picks.join(",")));
  if (countEl) countEl.textContent = String(count);
}

function renderTabs() {
  if (!tabsEl) return;
  tabsEl.replaceChildren(
    ...CATEGORIES.map((cat) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.textContent = cat;
      btn.setAttribute("role", "tab");
      btn.setAttribute("aria-selected", String(cat === currentCategory));
      btn.onclick = () => {
        currentCategory = cat;
        renderTabs();
        renderLessons();
      };
      return btn;
    })
  );
}

function renderLessons() {
  if (!gridEl) return;
  const items = JSON.parse(wasm.videos_json(currentCategory, currentQuery));
  if (items.length === 0) {
    const empty = document.createElement("p");
    empty.className = "section-sub";
    empty.textContent = "No matching lessons found. Try clearing your search!";
    gridEl.replaceChildren(empty);
    return;
  }

  gridEl.replaceChildren(
    ...items.map((item) => {
      const card = document.createElement("article");
      card.className = "module-card";

      const top = document.createElement("div");
      top.className = "module-top";

      const cat = document.createElement("span");
      cat.className = "module-cat";
      cat.textContent = item.category;

      const date = document.createElement("span");
      date.className = "module-date";
      date.textContent = item.published;

      top.append(cat, date);

      const title = document.createElement("h3");
      title.className = "module-title";
      title.textContent = item.title;

      const note = document.createElement("p");
      note.className = "module-note";
      note.textContent = item.summary;

      const actions = document.createElement("div");
      actions.className = "card-actions";

      const watch = document.createElement("a");
      watch.className = "watch-link";
      watch.href = `https://youtu.be/${item.videoId}`;
      watch.target = "_blank";
      watch.rel = "noopener noreferrer";
      watch.textContent = "▶ Watch";

      const pickBtn = document.createElement("button");
      pickBtn.type = "button";
      const inList = picks.includes(item.id);
      pickBtn.className = `pick-btn${inList ? " picked" : ""}`;
      pickBtn.textContent = inList ? "Saved ✓" : "+ Study List";
      pickBtn.onclick = () => {
        picks = picks.includes(item.id)
          ? picks.filter((id) => id !== item.id)
          : [...picks, item.id];
        savePicks();
        updatePlaylistBar();
        renderLessons();
      };

      actions.append(watch, pickBtn);
      card.append(top, title, note, actions);
      return card;
    })
  );
}

function renderQuiz() {
  const q = JSON.parse(wasm.quiz_json(quizIndex));
  quizAnswered = false;
  if (quizReadingEl) quizReadingEl.textContent = `Q${(quizIndex % q.total) + 1}/${q.total} · ${q.reading}`;
  if (quizPromptEl) quizPromptEl.textContent = q.prompt;
  if (quizFeedbackEl) quizFeedbackEl.textContent = "";
  if (!quizOptionsEl) return;

  quizOptionsEl.replaceChildren(
    ...q.options.map((opt, idx) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "quiz-opt";
      btn.textContent = opt;
      btn.onclick = () => {
        if (quizAnswered) return;
        quizAnswered = true;
        const res = JSON.parse(wasm.check_quiz_json(quizIndex, idx));
        quizTotal += 1;
        if (res.correct) quizScore += 1;
        if (quizScoreEl) quizScoreEl.textContent = String(quizScore);
        if (quizTotalEl) quizTotalEl.textContent = String(quizTotal);
        Array.from(quizOptionsEl.children).forEach((el, i) => {
          if (i === res.correctIdx) el.classList.add("correct");
          else if (i === idx && !res.correct) el.classList.add("wrong");
        });
        if (quizFeedbackEl) {
          quizFeedbackEl.textContent = `${res.correct ? "✅ Correct!" : "❌ Not quite."} ${res.explanation}`;
        }
      };
      return btn;
    })
  );
}

if (searchEl) {
  searchEl.addEventListener("input", (e) => {
    currentQuery = e.target.value || "";
    renderLessons();
  });
}

if (clearBtn) {
  clearBtn.addEventListener("click", () => {
    picks = [];
    savePicks();
    updatePlaylistBar();
    renderLessons();
  });
}

if (quizNextBtn) {
  quizNextBtn.addEventListener("click", () => {
    quizIndex += 1;
    renderQuiz();
  });
}

renderTabs();
updatePlaylistBar();
renderLessons();
renderQuiz();
