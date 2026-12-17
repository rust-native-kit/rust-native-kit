// A single request owns this worker until it replies or is terminated.
// Reuse the page's compiled module. Each worker has private Wasm memory.
let app;
let ready;
self.onmessage = async event => {
  try {
    const [module, name, bytes] = event.data;
    if (!ready) {
      app = await import("./pkg/app.js");
      ready = app.default({ module_or_path: module });
    }
    await ready;
    if (!name.startsWith("__rnkit_worker_") || !Object.hasOwn(app, name)) {
      throw new Error("Unknown RNKit worker export");
    }
    const result = app[name](bytes);
    self.postMessage([true, result], [result.buffer]);
  } catch (error) {
    self.postMessage([false, String(error)]);
  }
};
