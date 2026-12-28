try {
  const {default: init} = await import("/pkg/bluecrafting_web.js");
  await init();
  window.addEventListener("pagehide", event => {
    if (event.persisted) return;
    const data = document.querySelector("main")?.dataset;
    for (const id of [data?.world, data?.pending]) {
      if (id) fetch("/api/worlds/" + encodeURIComponent(id), {method: "DELETE", keepalive: true});
    }
  });
} catch (error) {
  document.body.textContent = "Could not start Bluecrafting. Check the server and reload.";
  console.error(error);
}
