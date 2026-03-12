const statusEl = document.getElementById("status");
const sourceEl = document.getElementById("source");
const copyBtn = document.getElementById("copySource");

async function loadSource() {
  try {
    const res = await fetch("./main-file.txt", { cache: "no-store" });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const text = await res.text();
    sourceEl.textContent = text;
    statusEl.textContent = `Loaded ${text.length.toLocaleString()} chars`;
  } catch (e) {
    statusEl.textContent = "Failed to load source";
    sourceEl.textContent = String(e?.message ?? e);
  }
}

copyBtn?.addEventListener("click", async () => {
  const text = sourceEl?.textContent ?? "";
  if (!text) return;
  try {
    await navigator.clipboard.writeText(text);
    copyBtn.textContent = "Copied";
    window.setTimeout(() => (copyBtn.textContent = "Copy source"), 1000);
  } catch {
    copyBtn.textContent = "Copy failed";
    window.setTimeout(() => (copyBtn.textContent = "Copy source"), 1200);
  }
});

loadSource();

