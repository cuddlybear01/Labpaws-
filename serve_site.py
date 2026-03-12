#!/usr/bin/env python3
from http.server import ThreadingHTTPServer, SimpleHTTPRequestHandler
import os
import pathlib


def main() -> None:
    root = pathlib.Path(__file__).resolve().parent
    site = root / "site"
    if not site.exists():
        raise SystemExit(f"Missing site directory: {site}")

    os.chdir(site)
    host = "127.0.0.1"
    port = 5173
    server = ThreadingHTTPServer((host, port), SimpleHTTPRequestHandler)
    print(f"Serving {site} at http://{host}:{port}", flush=True)
    server.serve_forever()


if __name__ == "__main__":
    main()

