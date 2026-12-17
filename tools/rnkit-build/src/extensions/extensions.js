__IMPORTS__
const cleanups = [];
function attach(install) {
  const cleanup = install(document.getElementById("app"));
  if (typeof cleanup !== "function") throw new TypeError("An RNKit web extension must return a cleanup function");
  cleanups.push(cleanup);
}
function close() {
  const errors = [];
  while (cleanups.length) {
    try { cleanups.pop()(); } catch (error) { errors.push(error); }
  }
  if (errors.length) throw new AggregateError(errors, "RNKit extension cleanup");
}
try {
__INSTALL__
} catch (cause) {
  close();
  throw cause;
}
window.addEventListener("pagehide", event => {
  if (!event.persisted) close();
});
