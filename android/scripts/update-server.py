"""The shop's server of update-check.sh: it hands out an app and refuses all else, as to an app that is too old.

update-server.py FOLDER PORT-FILE. In FOLDER are cert.pem, key.pem, app.json (the answer to GET app), app.apk
and mode: whole, cut (the download breaks off half-way) or slow (it takes minutes).
"""

import http.server
import pathlib
import ssl
import sys
import time

folder = pathlib.Path(sys.argv[1])
CHUNK = 256 * 1024


class Shop(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        path = self.path.partition("/v1/")[2]
        if path == "app":
            self.answer(200, "application/json", (folder / "app.json").read_bytes())
        elif path.startswith("app/"):
            self.hand_out((folder / "app.apk").read_bytes(), (folder / "mode").read_text().strip())
        else:
            self.refuse()

    def do_POST(self):
        self.rfile.read(int(self.headers.get("Content-Length", 0)))
        self.refuse()

    def refuse(self):
        self.answer(426, "application/json", b'{"message":"Update the app.","code":"app_outdated"}')

    def answer(self, status, kind, body):
        self.head(status, kind, len(body))
        self.wfile.write(body)

    def hand_out(self, app, mode):
        self.head(200, "application/vnd.android.package-archive", len(app))
        for start in range(0, len(app) // 2 if mode == "cut" else len(app), CHUNK):
            self.wfile.write(app[start:start + CHUNK])
            if mode == "slow":
                time.sleep(0.5)
        self.close_connection = True

    def head(self, status, kind, length):
        self.send_response(status)
        self.send_header("x-wattlark-api", "1")
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(length))
        self.end_headers()

    def log_message(self, *_):
        pass


class Server(http.server.ThreadingHTTPServer):
    def handle_error(self, *_):
        """A device that goes away in the middle is what is tried here."""


tls = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
tls.load_cert_chain(folder / "cert.pem", folder / "key.pem")
server = Server(("127.0.0.1", 0), Shop)
server.socket = tls.wrap_socket(server.socket, server_side=True)
pathlib.Path(sys.argv[2]).write_text(str(server.server_address[1]))
server.serve_forever()
