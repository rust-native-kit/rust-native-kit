// Shows a message, also when no page of the app is open. The body of the
// push is JSON: title, body, link and any other text under data.
const pages = () => self.clients.matchAll({ type: "window", includeUncontrolled: true });
// This file lives in rnkit-extensions/src/<package>/web/ below the app.
const home = new URL("../../../../", self.location.href).href;

self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("push", (event) => {
  let sent = {};
  try {
    sent = event.data?.json() ?? {};
  } catch {
    sent = { body: event.data.text() };
  }
  const { title = "", body = "", link = null, tag, data = {} } = sent;
  const message = { title, body, link, data };
  event.waitUntil(
    (async () => {
      for (const page of await pages()) page.postMessage({ rnkitPush: "message", message });
      // Browsers take the permission away from a page that hides messages.
      await self.registration.showNotification(title || self.location.host, { body, tag, data: { link } });
    })(),
  );
});
self.addEventListener("notificationclick", (event) => {
  event.notification.close();
  let link = home;
  try {
    const wanted = new URL(event.notification.data?.link ?? home, home);
    if (/^https?:$/.test(wanted.protocol)) link = wanted.href;
  } catch {
    // An unreadable link opens the app.
  }
  event.waitUntil(
    (async () => {
      const page = (await pages()).find((page) => page.url.startsWith(home));
      if (!page) return self.clients.openWindow(link);
      await page.focus();
      if (event.notification.data?.link) page.postMessage({ rnkitPush: "open", link });
    })(),
  );
});
