// Served by rnkit dev in memory. Build products on disk stay unchanged.
(function reportOutput() {
  const waiting = [];
  let sending = false;
  async function send() {
    if (sending) return;
    sending = true;
    while (waiting.length) {
      const entries = waiting.splice(0, 64);
      try {
        await fetch("/__rnkit/output", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          cache: "no-store",
          body: JSON.stringify(entries),
        });
      } catch {
        // The browser console still has every entry.
      }
    }
    sending = false;
  }
  const report = (text) => {
    if (waiting.length < 1024) waiting.push(text.slice(0, 2048));
    send();
  };
  const describe = (value) => {
    if (typeof value === "string") return value;
    if (value instanceof Error) return value.stack || String(value);
    try {
      return JSON.stringify(value) ?? String(value);
    } catch {
      return String(value);
    }
  };
  for (const level of ["log", "info", "warn", "error", "debug"]) {
    const print = console[level];
    console[level] = (...values) => {
      print.apply(console, values);
      report(values.map(describe).join(" "));
    };
  }
  addEventListener("error", (event) => {
    if (event.message) report(event.message);
  });
  addEventListener("unhandledrejection", (event) =>
    report("Unhandled rejection: " + describe(event.reason)),
  );
})();
(async function followBuilds() {
  const generation = Number(document.currentScript.dataset.generation);
  let message, last, previousProbe;
  let revision = 0;
  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  for (;;) {
    try {
      const reply = await fetch("/__rnkit/changes?since=" + revision, {
        cache: "no-store",
      });
      if (reply.status === 204) continue;
      if (!reply.ok) throw new Error();
      const status = await reply.json();
      if (status.generation !== generation) {
        if (status.build) globalThis.__rnkitPrepareRestart?.(status.build);
        location.reload();
        return;
      }
      if (status.probe && status.probe !== previousProbe) {
        const request = status.probe;
        for (let i = 0; i < 100 && !globalThis.__rnkitInspect; i++) await sleep(12);
        const answer = (await picture(request)) ?? globalThis.__rnkitInspect?.(request);
        if (answer) {
          await fetch("/__rnkit/inspection", {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            cache: "no-store",
            body: answer,
          });
          previousProbe = request;
        }
      }
      let problem = status.failed
        ? "Build failed. Showing the last successful build. See the terminal for details."
        : "";
      for (const update of [status.module, status.patch]) {
        if (!update || update === last) continue;
        // A new tab may receive a cumulative update before Wasm mounts.
        for (let i = 0; i < 300 && !globalThis.__rnkitApply; i++) await sleep(50);
        if (globalThis.__rnkitApply?.(update)) last = update;
        else {
          problem = "The new code could not start. Showing the last working screen. See the terminal for details.";
          break;
        }
      }
      if (!problem) {
        message?.remove();
        message = undefined;
      } else if (!message) {
        message = document.createElement("div");
        message.role = "status";
        message.style.cssText =
          "position:fixed;z-index:2147483647;inset:auto 12px 12px;max-width:28em;margin:auto;padding:12px;background:#561617;color:white;border-radius:12px;font:14px/1.4 system-ui;pointer-events:none";
        document.body.appendChild(message);
      }
      if (message) message.textContent = problem;
      revision = status.revision;
      continue;
    } catch {
      // A stopped dev server leaves the mounted app usable.
    }
    await sleep(1300);
  }
})();
