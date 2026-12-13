"""Exercise the real Windows native startup dialog without changing the machine."""
import ctypes as c
from ctypes import wintypes as w
import os
from pathlib import Path
import subprocess
import sys
import time

u = c.WinDLL("user32", use_last_error=True)
callback = c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
u.EnumWindows.argtypes = (callback, w.LPARAM)
u.EnumChildWindows.argtypes = (w.HWND, callback, w.LPARAM)
u.GetWindowThreadProcessId.argtypes = (w.HWND, c.POINTER(w.DWORD))
u.GetWindowTextW.argtypes = (w.HWND, w.LPWSTR, c.c_int)
u.GetDlgItem.argtypes = (w.HWND, c.c_int)
u.GetDlgItem.restype = w.HWND
u.PostMessageW.argtypes = (w.HWND, w.UINT, w.WPARAM, w.LPARAM)


def title(hwnd):
    buffer = c.create_unicode_buffer(2048)
    u.GetWindowTextW(hwnd, buffer, len(buffer))
    return buffer.value


def exercise(exe, root, mode):
    work = root / mode
    work.mkdir()
    browser = work / "browser"
    if mode == "damaged":
        browser.mkdir()
        (browser / "msedgewebview2.exe").write_bytes(b"invalid test file")
    env = dict(os.environ, WEBVIEW2_USER_DATA_FOLDER=str(work / "profile"))
    args = [exe, "--save-dir", str(work / "saves")]
    if mode == "setup":
        # Use an installed runtime and force an error inside Tauri's setup callback.
        env.pop("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", None)
        args.pop()
    else:
        env["WEBVIEW2_BROWSER_EXECUTABLE_FOLDER"] = str(browser)
    child = subprocess.Popen(args, cwd=work, env=env)
    found = []

    @callback
    def visit(hwnd, _):
        pid = w.DWORD()
        u.GetWindowThreadProcessId(hwnd, c.byref(pid))
        if pid.value == child.pid and title(hwnd) == "AIHack Desktop":
            found.append(hwnd)
        return True

    try:
        deadline = time.monotonic() + 45
        while not found and time.monotonic() < deadline and child.poll() is None:
            u.EnumWindows(visit, 0)
            time.sleep(0.15)
        if not found:
            raise RuntimeError(f"{mode}: native dialog missing (exit={child.poll()})")
        labels = []
        u.EnumChildWindows(found[0], callback(lambda hwnd, _: labels.append(title(hwnd)) or True), 0)
        message = " ".join(labels)
        print(mode, message, flush=True)
        if not all(k in message for k in ["WebView2 Runtime", "Offline", "Classic"]):
            raise RuntimeError("Missing recovery instructions")
        ok = u.GetDlgItem(found[0], 1) or u.GetDlgItem(found[0], 2)
        if not ok or not u.PostMessageW(ok, 0xF5, 0, 0):  # BM_CLICK
            raise RuntimeError("Cannot acknowledge native error")
        if child.wait(timeout=15) != 1 or list(work.rglob("*-save.json")):
            raise RuntimeError("Unsafe startup failure")
    finally:
        if child.poll() is None:
            child.kill()
            child.wait()


if __name__ == "__main__":
    for condition in ("missing", "damaged", "setup"):
        exercise(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), condition)
