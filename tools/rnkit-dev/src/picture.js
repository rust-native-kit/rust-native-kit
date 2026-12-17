// A page cannot take a picture of itself, so draw what it shows on a canvas.
const picture = (() => {
  const images = new Map();
  const load = (url) => {
    if (!images.has(url)) {
      const image = new Image();
      image.crossOrigin = "anonymous";
      image.src = url;
      images.set(url, image.decode().then(() => image, () => null));
    }
    return images.get(url);
  };
  const clear = (color) => color === "transparent" || /,\s*0\)$/.test(color);
  function lines(node) {
    const found = [];
    const range = document.createRange();
    const text = node.data;
    for (let i = 0; i < text.length; ) {
      const size = text.codePointAt(i) > 65535 ? 2 : 1;
      range.setStart(node, i);
      range.setEnd(node, i + size);
      const box = range.getClientRects()[0];
      const last = found.at(-1);
      if (box && last && Math.abs(last.y - box.y) < 2) last.text += text.slice(i, i + size);
      else if (box) found.push({ text: text.slice(i, i + size), x: box.x, y: box.y, h: box.height });
      i += size;
    }
    return found;
  }
  async function draw() {
    const { innerWidth: w, innerHeight: h } = window;
    const scale = Math.min(devicePixelRatio || 1, 1500 / Math.max(w, h));
    const canvas = document.createElement("canvas");
    canvas.width = w * scale;
    canvas.height = h * scale;
    const ink = canvas.getContext("2d");
    ink.scale(scale, scale);
    const page = getComputedStyle(document.body).backgroundColor;
    const dark = getComputedStyle(document.documentElement).colorScheme === "dark" || (matchMedia("(prefers-color-scheme: dark)").matches && !/^light$/.test(getComputedStyle(document.documentElement).colorScheme));
    ink.fillStyle = clear(page) ? (dark ? "#121212" : "#fff") : page;
    ink.fillRect(0, 0, w, h);
    const shape = (r, radius) => {
      ink.beginPath();
      ink.roundRect(r.x, r.y, r.width, r.height, Math.min(radius, r.width / 2, r.height / 2));
    };
    const visit = async (node) => {
      if (node.nodeType === 3) {
        if (!node.data.trim()) return;
        const style = getComputedStyle(node.parentElement);
        ink.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
        ink.letterSpacing = style.letterSpacing === "normal" ? "0px" : style.letterSpacing;
        ink.fillStyle = style.color;
        ink.textBaseline = "alphabetic";
        const box = ink.measureText("Hg");
        const tall = box.fontBoundingBoxAscent + box.fontBoundingBoxDescent;
        for (const line of lines(node)) ink.fillText(line.text.replace(/\n$/, ""), line.x, line.y + (line.h - tall) / 2 + box.fontBoundingBoxAscent);
        return;
      }
      if (node.nodeType !== 1 || /^(SCRIPT|STYLE|TEMPLATE|LINK)$/.test(node.tagName)) return;
      const style = getComputedStyle(node);
      if (style.display === "none" || style.visibility === "hidden" || style.opacity === "0") return;
      const r = node.getBoundingClientRect();
      ink.save();
      ink.globalAlpha *= Number(style.opacity);
      const radius = parseFloat(style.borderTopLeftRadius) || 0;
      const seen = r.width > 0 && r.height > 0 && r.right > 0 && r.bottom > 0 && r.x < w && r.y < h;
      if (seen) {
        const shadow = /(rgba?\([^)]*\)) (-?[\d.]+)px (-?[\d.]+)px ([\d.]+)px ([\d.]+)px( inset)?/g;
        const fill = !clear(style.backgroundColor);
        for (const [, color, x, y, blur, spread, inset] of style.boxShadow.matchAll(shadow)) {
          if (inset || !fill) continue;
          ink.save();
          ink.shadowColor = color;
          ink.shadowOffsetX = x * scale;
          ink.shadowOffsetY = y * scale;
          ink.shadowBlur = blur * scale;
          ink.fillStyle = style.backgroundColor;
          shape(r, radius + Number(spread));
          ink.fill();
          ink.restore();
        }
        const mask = /url\("([^"]+)"\)/.exec(style.maskImage || style.webkitMaskImage || "");
        if (mask) {
          const image = await load(mask[1]);
          if (image) {
            const cut = document.createElement("canvas");
            cut.width = Math.max(1, r.width * scale);
            cut.height = Math.max(1, r.height * scale);
            const pen = cut.getContext("2d");
            const fit = Math.min(cut.width / image.width, cut.height / image.height);
            pen.drawImage(image, (cut.width - image.width * fit) / 2, (cut.height - image.height * fit) / 2, image.width * fit, image.height * fit);
            pen.globalCompositeOperation = "source-in";
            pen.fillStyle = style.backgroundColor;
            pen.fillRect(0, 0, cut.width, cut.height);
            ink.drawImage(cut, r.x, r.y, r.width, r.height);
          }
        } else {
          shape(r, radius);
          if (fill) {
            ink.fillStyle = style.backgroundColor;
            ink.fill();
          }
          const gradient = /linear-gradient\(to ([a-z ]+), (rgba?\([^)]*\)), (rgba?\([^)]*\))\)/.exec(style.backgroundImage);
          if (gradient) {
            const [, side, from, to] = gradient;
            const x = side.includes("right") ? r.width : 0;
            const y = side.includes("bottom") ? r.height : side.includes("top") ? -r.height : 0;
            const top = y < 0 ? r.bottom : r.y;
            const paint = ink.createLinearGradient(r.x, top, r.x + x, top + y);
            paint.addColorStop(0, from);
            paint.addColorStop(1, to);
            ink.fillStyle = paint;
            ink.fill();
          }
          for (const [, color, , , , spread, inset] of style.boxShadow.matchAll(shadow)) {
            if (!inset || !Number(spread)) continue;
            const half = spread / 2;
            ink.strokeStyle = color;
            ink.lineWidth = Number(spread);
            shape({ x: r.x + half, y: r.y + half, width: r.width - half * 2, height: r.height - half * 2 }, Math.max(0, radius - half));
            ink.stroke();
          }
        }
        if (node.tagName === "CANVAS" && node.width && node.height) ink.drawImage(node, r.x, r.y, r.width, r.height);
        if (node.tagName === "IMG" && node.complete && node.naturalWidth) ink.drawImage(node, r.x, r.y, r.width, r.height);
        control(node, style, r);
      }
      if (style.overflowX !== "visible" || style.overflowY !== "visible") {
        shape(r, radius);
        ink.clip();
      }
      for (const child of node.childNodes) await visit(child);
      ink.restore();
    };
    const round = (x, y, width, height, color) => {
      ink.fillStyle = color;
      shape({ x, y, width, height }, height / 2);
      ink.fill();
    };
    const control = (node, style, r) => {
      const tint = style.getPropertyValue("--rnkit-tint") || "#636366";
      const off = "rgb(142 142 147 / 36%)";
      if (node.matches("input.rnkit-switch")) round(node.checked ? r.right - 22 : r.x + 2, r.y + 2, 20, 20, "#fff");
      else if (node.matches("input.rnkit-slider, progress")) {
        const min = Number(node.min || 0);
        const part = (Number(node.value) - min) / (Number(node.max) - min || 1);
        const y = r.y + r.height / 2;
        round(r.x, y - 2, r.width, 4, off);
        if (node.tagName === "PROGRESS") round(r.x, y - 2, r.width * part, 4, tint);
        else {
          const x = r.x + 10 + (r.width - 20) * part;
          round(r.x, y - 2, x - r.x, 4, tint);
          round(x - 10.5, y - 10.5, 21, 21, "#0000002e");
          round(x - 10, y - 10, 20, 20, "#fff");
        }
      } else if (node.matches("input[type=checkbox], input[type=radio]")) {
        shape(r, node.type === "radio" ? r.height : 3);
        ink.fillStyle = node.checked ? tint : "#fff";
        ink.fill();
        ink.strokeStyle = node.checked ? tint : "#8e8e93";
        ink.lineWidth = 1;
        ink.stroke();
        if (node.checked) round(r.x + r.width * 0.3, r.y + r.height * 0.3, r.width * 0.4, r.height * 0.4, "#fff");
      } else if (node.matches("input, textarea, select")) {
        const text = node.tagName === "SELECT" ? node.selectedOptions[0]?.text : node.type === "password" ? "•".repeat(node.value.length) : node.value || node.placeholder;
        ink.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
        ink.fillStyle = style.color;
        if (!node.value) ink.globalAlpha *= 0.3;
        ink.textBaseline = "middle";
        const top = node.tagName === "TEXTAREA" ? r.y + parseFloat(style.paddingTop) + parseFloat(style.fontSize) * 0.7 : r.y + r.height / 2;
        for (const [i, line] of String(text ?? "").split("\n").entries()) ink.fillText(line, r.x + parseFloat(style.paddingLeft), top + i * parseFloat(style.fontSize) * 1.3);
      }
    };
    for (const child of document.body.childNodes) await visit(child);
    return canvas.toDataURL("image/jpeg", 0.88).split(",")[1];
  }
  return async (text) => {
    const probe = JSON.parse(text);
    if (probe.call.method !== "screen.image") return null;
    // The app checks that the question belongs to this run.
    const checked = globalThis.__rnkitInspect?.(text);
    if (!checked) return null;
    const answer = JSON.parse(checked);
    if (answer.reply.error?.message !== "IMAGE_UNSUPPORTED") return checked;
    const data = await draw().catch(() => null);
    if (!data) return checked;
    answer.reply = { jsonrpc: "2.0", id: probe.call.id, result: { kind: "image", window: probe.call.params.window, format: "jpeg", data } };
    return JSON.stringify(answer);
  };
})();
