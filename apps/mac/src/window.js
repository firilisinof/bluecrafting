for (const name of ["dragover", "drop"]) {
  window.addEventListener(name, event => event.preventDefault(), true);
}
window.addEventListener("keydown", event => {
  if (event.metaKey && event.key.toLowerCase() === "r") event.preventDefault();
}, true);
window.addEventListener("contextmenu", event => {
  if (!event.target.closest("input, textarea, [contenteditable]")) event.preventDefault();
}, true);
