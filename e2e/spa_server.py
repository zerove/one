#!/usr/bin/env python3
"""Serve static files with SPA fallback to index.html for client routes."""
import os
import sys
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer


class SPAHandler(SimpleHTTPRequestHandler):
    # Optional runtime API base override (e.g. SPA_API_BASE_URL=http://127.0.0.1:3100).
    # dx bundle index.html hardcodes apiBaseUrl=http://127.0.0.1:3000; the auth E2E
    # runs the real server on 3100 to avoid 3000/9099 occupants, so rewrite that
    # literal on the fly. Unset/empty keeps byte-identical default behavior.
    api_base_url = os.environ.get("SPA_API_BASE_URL", "").strip()

    def __init__(self, *args, directory=None, **kwargs):
        super().__init__(*args, directory=directory, **kwargs)

    def do_GET(self):
        # Try normal file serving first
        path = self.translate_path(self.path)
        if os.path.isdir(path):
            index = os.path.join(path, "index.html")
            if os.path.isfile(index):
                self.path = self.path.rstrip("/") + "/index.html"
            else:
                # serve index for SPA
                self.path = "/index.html"
        elif not os.path.isfile(path):
            # No such file (e.g. /login) -> SPA fallback
            self.path = "/index.html"
        if self.api_base_url and self.path.rstrip("/").endswith("index.html"):
            return self._serve_index_with_api_base()
        return super().do_GET()

    def _serve_index_with_api_base(self):
        index_path = self.translate_path("/index.html")
        with open(index_path, "rb") as f:
            body = f.read()
        body = body.replace(
            b"http://127.0.0.1:3000", self.api_base_url.encode()
        )
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


def main():
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 9099
    directory = sys.argv[2] if len(sys.argv) > 2 else "."
    server_address = ("127.0.0.1", port)
    handler = lambda *a, **kw: SPAHandler(*a, directory=directory, **kw)
    httpd = ThreadingHTTPServer(server_address, handler)
    print(f"Serving {directory} at http://127.0.0.1:{port} (SPA fallback)")
    httpd.serve_forever()


if __name__ == "__main__":
    main()
