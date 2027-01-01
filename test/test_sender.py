"""send-to-x3.ps1 against a stand-in reader: py -3.11 -m unittest test.test_sender

The stand-in follows CrossPointWebServer.cpp: 400 for an existing name without overwrite, a
folder that exists is a 400 too, and upload paths come from the query string.
"""
import json
import pathlib
import subprocess
import tempfile
import threading
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, urlsplit

ROOT = pathlib.Path(__file__).resolve().parent.parent
FIRMWARE = bytes([0xE9, 6, 2, 0x2F]) + bytes(8) + bytes([5, 0]) + bytes(5000)  # ESP32-C3 image header


class Reader(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def reply(self, code, body, kind="text/plain"):
        data = body.encode("utf-8")
        self.send_response(code)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        url = urlsplit(self.path)
        s = self.server
        if url.path == "/api/status":
            return self.reply(200, json.dumps(s.status), "application/json")
        if url.path == "/api/files":
            at = parse_qs(url.query)["path"][0].rstrip("/") + "/"
            rows = [{"name": p[len(at):], "size": len(d) - s.lose, "isDirectory": False, "isEpub": False}
                    for p, d in s.files.items() if p.startswith(at) and "/" not in p[len(at):]]
            return self.reply(200, json.dumps(rows, ensure_ascii=False), "application/json")
        self.reply(404, "no")

    def do_POST(self):
        url = urlsplit(self.path)
        s = self.server
        body = self.rfile.read(int(self.headers["Content-Length"]))
        if url.path == "/mkdir":
            form = {k: v[0] for k, v in parse_qs(body.decode("ascii")).items()}
            path = form.get("path", "/").rstrip("/") + "/" + form["name"]
            if path in s.folders:
                return self.reply(400, "Folder already exists")
            s.folders.append(path)
            return self.reply(200, "Folder created")
        query = parse_qs(url.query)
        edge = b"--" + self.headers["Content-Type"].split("boundary=")[1].replace('"', "").encode()
        head, data = body.split(edge)[1][2:].split(b"\r\n\r\n", 1)
        line = next(h for h in head.split(b"\r\n") if h.lower().startswith(b"content-disposition"))
        name = line.decode("utf-8").split('filename="')[1].split('"')[0]
        folder = query["path"][0].rstrip("/")
        path = folder + "/" + name
        if folder and folder not in s.folders:
            return self.reply(400, "Failed to create file on SD card")
        if path in s.files and query.get("overwrite") != ["1"]:
            return self.reply(400, "File already exists: " + name)
        s.files[path] = data[:-2]
        self.reply(200, "File uploaded successfully: " + name)


class SenderTest(unittest.TestCase):
    def setUp(self):
        self.reader = ThreadingHTTPServer(("127.0.0.1", 0), Reader)
        self.reader.files, self.reader.folders, self.reader.lose = {}, [], 0
        self.reader.status = {"version": "2.1.0", "device": "X3", "ip": "127.0.0.1"}
        threading.Thread(target=self.reader.serve_forever, daemon=True).start()
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.addCleanup(self.reader.server_close)
        self.addCleanup(self.reader.shutdown)
        self.tmp = pathlib.Path(tmp.name)

    def file(self, name, data):
        path = self.tmp / name
        path.write_bytes(data)
        return "'" + str(path) + "'"

    def send(self, args, address=None):
        address = address or "127.0.0.1:%d" % self.reader.server_port
        cmd = "[Console]::OutputEncoding=[Text.Encoding]::UTF8; & '%s' -Reader '%s' %s; exit $LASTEXITCODE" % (
            ROOT / "send-to-x3.ps1", address, args)
        run = subprocess.run(["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", cmd],
                             capture_output=True, timeout=60)
        return run.returncode, (run.stdout + run.stderr).decode("utf-8", "replace")

    def test_books_with_vietnamese_names(self):
        one, two = self.file("Số đỏ [1936].epub", b"\r\n--one" * 9000), self.file("two & 100%.epub", b"2")
        code, out = self.send("-Book %s,%s" % (one, two))
        self.assertEqual(code, 0, out)
        self.assertEqual(self.reader.files, {"/Books/Số đỏ [1936].epub": b"\r\n--one" * 9000,
                                             "/Books/two & 100%.epub": b"2"})

    def test_wildcard_sends_every_match(self):
        self.file("a.epub", b"a"), self.file("b.epub", b"b"), self.file("c.jpg", b"c")
        code, out = self.send("-Book '%s'" % (self.tmp / "*.epub"))
        self.assertEqual(code, 0, out)
        self.assertEqual(sorted(self.reader.files), ["/Books/a.epub", "/Books/b.epub"])

    def test_existing_book_is_kept_unless_asked(self):
        self.reader.folders, self.reader.files = ["/Books"], {"/Books/a.epub": b"old"}
        book = self.file("a.epub", b"newer")
        code, out = self.send("-Book " + book)
        self.assertNotEqual(code, 0)
        self.assertIn("already exists", out)
        self.assertEqual(self.reader.files["/Books/a.epub"], b"old")
        code, out = self.send("-Book %s -Overwrite" % book)
        self.assertEqual(code, 0, out)
        self.assertEqual(self.reader.files["/Books/a.epub"], b"newer")

    def test_app_replaces_the_old_version(self):
        for _ in range(2):
            code, out = self.send("-App")
            self.assertEqual(code, 0, out)
        want = {"/plugins/x3-home/" + n: (ROOT / "build" / n).read_bytes() for n in ("app.bin", "manifest.json")}
        self.assertEqual(self.reader.files, want)

    def test_firmware_files_keep_their_names(self):
        # The reader's confirm screen shows only the file name.
        self.reader.files = {"/x3-home.bin": b"old"}
        files = self.file("x3-home.bin", FIRMWARE), self.file("crosspoint-2.1.0-x3-x4.bin", FIRMWARE + b"2")
        code, out = self.send("-Firmware %s,%s" % files)
        self.assertEqual(code, 0, out)
        self.assertEqual(self.reader.files, {"/x3-home.bin": FIRMWARE, "/crosspoint-2.1.0-x3-x4.bin": FIRMWARE + b"2"})

    def test_one_bad_firmware_stops_the_good_one(self):
        code, out = self.send("-Firmware %s,%s" % (self.file("ok.bin", FIRMWARE), self.file("bad.bin", b"no")))
        self.assertNotEqual(code, 0, out)
        self.assertEqual(self.reader.files, {})

    def test_wrong_firmware_is_not_sent(self):
        other_chip = FIRMWARE[:12] + bytes([9]) + FIRMWARE[13:]
        too_big = FIRMWARE + bytes(6553600)
        for data in (b"not firmware", other_chip, too_big):
            code, out = self.send("-Firmware " + self.file("fw.bin", data))
            self.assertNotEqual(code, 0, out)
        self.assertEqual(self.reader.files, {})

    def test_firmware_only_goes_to_an_x3(self):
        self.reader.status["device"] = "metalio_eink4_plus"
        code, out = self.send("-Firmware " + self.file("fw.bin", FIRMWARE))
        self.assertNotEqual(code, 0, out)
        self.assertEqual(self.reader.files, {})

    def test_short_file_on_the_card_is_an_error(self):
        self.reader.lose = 1
        code, out = self.send("-Book " + self.file("a.epub", b"abc"))
        self.assertNotEqual(code, 0, out)

    def test_no_reader(self):
        code, out = self.send("-Book " + self.file("a.epub", b"a"), "127.0.0.1:1")
        self.assertNotEqual(code, 0)
        self.assertIn("File Transfer", out)

    def test_missing_book(self):
        code, out = self.send("-Book 'C:\\nope\\none.epub'")
        self.assertNotEqual(code, 0)
        self.assertIn("none.epub", out)


if __name__ == "__main__":
    unittest.main()
