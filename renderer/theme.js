// Mørkt (standard) eller lyst tema – samme løsning og farver som Torrentry. Indlæses i <head>,
// så temaet er sat, før siden tegnes. Valget huskes i localStorage (skal.theme).
(() => {
  const root = document.documentElement;
  const read = () => { try { return localStorage.getItem('skal.theme'); } catch { return null; } };
  // Titellinjen i Windows følger med
  const native = (t) => window.__TAURI__?.window?.getCurrentWindow().setTheme(t).catch(() => {});
  root.dataset.theme = read() === 'light' ? 'light' : 'dark';
  window.Theme = {
    get: () => root.dataset.theme,
    set(t) {
      root.dataset.theme = t === 'light' ? 'light' : 'dark';
      try { localStorage.setItem('skal.theme', root.dataset.theme); } catch { /* gælder så kun til appen lukkes */ }
      native(root.dataset.theme);
    },
    reload() { this.set(read()); },
  };
  addEventListener('DOMContentLoaded', () => native(root.dataset.theme));
})();
