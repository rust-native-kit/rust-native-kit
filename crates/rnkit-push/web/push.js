// The page's side of Web Push. Rust finds it as globalThis.rnkitPush.
let events = null;
const waiting = [];
const worker = new URL("./worker.js", import.meta.url);

function tell(event) {
  if (events) events(JSON.stringify(event));
  else waiting.push(event);
}
function bytes(key) {
  const text = atob(key.replace(/-/g, "+").replace(/_/g, "/"));
  return Uint8Array.from(text, (c) => c.charCodeAt(0));
}
async function own() {
  return navigator.serviceWorker.getRegistration(worker);
}
async function register(key) {
  if (!("serviceWorker" in navigator) || !("PushManager" in window)) return tell("unsupported");
  if (!key) return tell({ failed: "set PUSH_WEB_KEY under [package.metadata.rnkit.vars] to the public VAPID key" });
  try {
    const registration = await navigator.serviceWorker.register(worker);
    const options = { userVisibleOnly: true, applicationServerKey: bytes(key) };
    let subscription = await registration.pushManager.getSubscription();
    if (subscription) {
      const old = subscription.options.applicationServerKey;
      const same = old && String(new Uint8Array(old)) === String(options.applicationServerKey);
      if (!same) {
        await subscription.unsubscribe();
        subscription = null;
      }
    }
    // A worker that was just installed cannot subscribe before it is active.
    const starting = registration.installing || registration.waiting;
    if (!registration.active && starting) {
      await new Promise((ready) => {
        starting.addEventListener("statechange", () => {
          if (starting.state === "activated" || starting.state === "redundant") ready();
        });
      });
    }
    subscription ??= await registration.pushManager.subscribe(options);
    const { endpoint, keys } = subscription.toJSON();
    tell({ token: { service: "web", endpoint, p256dh: keys.p256dh, auth: keys.auth } });
  } catch (error) {
    tell({ failed: String(error) });
  }
}
async function unregister() {
  const subscription = await (await own())?.pushManager.getSubscription();
  await subscription?.unsubscribe();
}

export function install() {
  const receive = ({ data }) => {
    if (data?.rnkitPush === "message") tell({ message: data.message });
    // The page follows a link as if it had been pressed.
    if (data?.rnkitPush === "open") location.href = data.link;
  };
  navigator.serviceWorker?.addEventListener("message", receive);
  navigator.serviceWorker?.startMessages();
  globalThis.rnkitPush = {
    start(listener) {
      events = listener;
      waiting.splice(0).forEach(tell);
    },
    register: (key) => void register(key),
    unregister: () => void unregister().catch(() => {}),
  };
  return () => {
    navigator.serviceWorker?.removeEventListener("message", receive);
    delete globalThis.rnkitPush;
    events = null;
  };
}
