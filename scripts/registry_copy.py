#!/usr/bin/env python3
"""A local copy of crates.io for rehearsing a release.

It answers Cargo like the registry does: every package and version of the real
registry, plus the versions that `scripts/kit.py publish` put into the folder
while KIT_PUBLISH_DIR pointed at it. Nothing is sent to the real registry.

    python3 scripts/registry_copy.py <folder> [port]

Point Cargo at it with a CARGO_HOME of its own that holds this config.toml:

    [source.crates-io]
    replace-with = "copy"
    [source.copy]
    registry = "sparse+http://127.0.0.1:<port>/index/"
"""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import sys
import urllib.error
import urllib.request

FOLDER = Path(sys.argv[1]).resolve()
PORT = int(sys.argv[2]) if len(sys.argv) > 2 else 4873
REAL_INDEX = "https://index.crates.io/"
REAL_FILES = "https://static.crates.io/crates/{name}/{name}-{version}.crate"
CACHE = {}


def real(path):
    if path not in CACHE:
        request = urllib.request.Request(REAL_INDEX + path, headers={"User-Agent": "kit-release-rehearsal"})
        try:
            with urllib.request.urlopen(request, timeout=60) as response:
                CACHE[path] = response.read().decode()
        except urllib.error.HTTPError as error:
            if error.code != 404:
                raise
            CACHE[path] = None
    return CACHE[path]


class Registry(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def answer(self, status, body=b"", kind="text/plain", headers=()):
        self.send_response(status)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        for name, value in headers:
            self.send_header(name, value)
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        path = self.path.split("?")[0]
        if path == "/index/config.json":
            base = f"http://127.0.0.1:{PORT}"
            body = json.dumps({"dl": base + "/dl/{crate}/{version}", "api": base})
            return self.answer(200, body.encode(), "application/json")
        if path.startswith("/index/"):
            name = path[len("/index/"):]
            local = FOLDER / "index" / name
            added = local.read_text() if local.is_file() else ""
            versions = {json.loads(row)["vers"] for row in added.splitlines() if row.strip()}
            kept = [row for row in (real(name) or "").splitlines()
                    if row.strip() and json.loads(row)["vers"] not in versions]
            if not kept and not added:
                return self.answer(404)
            body = "\n".join(kept + [row for row in added.splitlines() if row.strip()]) + "\n"
            return self.answer(200, body.encode())
        if path.startswith("/dl/"):
            name, version = path[len("/dl/"):].split("/")[:2]
            local = FOLDER / "crates" / f"{name}-{version}.crate"
            if local.is_file():
                return self.answer(200, local.read_bytes(), "application/octet-stream")
            return self.answer(302, headers=[("Location", REAL_FILES.format(name=name, version=version))])
        self.answer(404)


if __name__ == "__main__":
    FOLDER.mkdir(parents=True, exist_ok=True)
    print(f"A copy of the registry in {FOLDER} on http://127.0.0.1:{PORT}/index/", flush=True)
    ThreadingHTTPServer(("127.0.0.1", PORT), Registry).serve_forever()
