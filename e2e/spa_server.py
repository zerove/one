#!/usr/bin/env python3
"""Serve static files with SPA fallback to index.html for client routes."""
import os
import sys
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer


class SPAHandler(SimpleHTTPRequestHandler):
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
        return super().do_GET()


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
