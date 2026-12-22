// Runs in a page that an app wrote itself. The frame has no access to the
// app around it, so both sides talk through messages.
(() => {
  const app = window.parent;
  const send = (data) => app.postMessage(data, "*");
  window.rnkit = { postMessage: (text) => send(String(text)) };
  window.addEventListener("message", (event) => {
    const data = event.data;
    if (event.source !== app || !data || data.rnkit !== "run") return;
    let value;
    let ok = true;
    try {
      value = JSON.stringify((0, eval)(data.code)) ?? "null";
    } catch (error) {
      ok = false;
      value = String(error);
    }
    send({ rnkit: "ran", id: data.id, ok, value });
  });
  document.addEventListener("click", (event) => {
    const link = event.target instanceof Element && event.target.closest("a[href]");
    const address = link && link.getAttribute("href");
    if (event.defaultPrevented || !address || address.startsWith("#")) return;
    event.preventDefault();
    send({ rnkit: "link", url: link.href });
  });
  const title = () => send({ rnkit: "title", text: document.title });
  document.addEventListener("DOMContentLoaded", () => {
    title();
    new MutationObserver(title).observe(document.head, { childList: true, subtree: true, characterData: true });
  });
})();
