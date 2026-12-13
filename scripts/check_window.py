"""Validate the packaged Windows Desktop startup without a debugging connection."""
import ctypes
from ctypes import wintypes as w
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
from package_products import APP, VERSION, read_archive, require, sums

user32 = ctypes.WinDLL("user32", use_last_error=True)
callback = ctypes.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
user32.EnumWindows.argtypes = (callback, w.LPARAM)
user32.GetWindowThreadProcessId.argtypes = (w.HWND, ctypes.POINTER(w.DWORD))
user32.GetWindowTextW.argtypes = (w.HWND, w.LPWSTR, ctypes.c_int)
user32.IsHungAppWindow.argtypes = (w.HWND,)
user32.PostMessageW.argtypes = (w.HWND, w.UINT, w.WPARAM, w.LPARAM)


def main_window(pid):
    found = []

    @callback
    def match(handle, _):
        owner = w.DWORD()
        user32.GetWindowThreadProcessId(handle, ctypes.byref(owner))
        if owner.value == pid:
            title = ctypes.create_unicode_buffer(256)
            user32.GetWindowTextW(handle, title, len(title))
            # The native startup error dialog is titled "AIHack Desktop".
            if title.value == "AIHack" and not user32.IsHungAppWindow(handle):
                found.append(handle)
        return True

    user32.EnumWindows(match, 0)
    return found[0] if found else None


def run(directory, work):
    exe = work / "aihack-desktop.exe"
    files = read_archive(directory / f"aihack-{VERSION}-desktop-windows-x64.zip")
    checksum = files.pop("SHA256SUMS")
    require(checksum == sums(files), "Desktop checksums")
    target = Path(os.environ.get("CARGO_TARGET_DIR", APP / "src-tauri/target"))
    require(files[exe.name] == (target/"release"/exe.name).read_bytes(), "Desktop build mismatch")
    exe.write_bytes(files[exe.name])
    profile = work / "profile"
    env = dict(os.environ, WEBVIEW2_USER_DATA_FOLDER=str(profile))
    env.pop("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", None)
    child = subprocess.Popen([exe, "--save-dir", work/"saves"], cwd=work, env=env)
    try:
        deadline = time.monotonic() + 60
        while time.monotonic() < deadline:
            require(child.poll() is None, f"Unexpected exit: {child.returncode}")
            if (profile / "EBWebView").is_dir() and main_window(child.pid):
                time.sleep(2)
                handle = main_window(child.pid)
                require(handle and child.poll() is None, "Desktop not responding")
                require(user32.PostMessageW(handle, 0x0010, 0, 0), "WM_CLOSE failed")
                require(child.wait(timeout=20) == 0, "Desktop exit failed")
                print("Packaged AIHack window responded, created isolated profile and exited normally")
                return
            time.sleep(0.25)
        raise TimeoutError("No responsive AIHack window with isolated runtime profile")
    finally:
        if child.poll() is None:
            child.kill()
            child.wait()


if __name__ == "__main__":
    temp = Path(tempfile.mkdtemp(prefix="aihack-window-"))
    try:
        run(Path(sys.argv[1]), temp)
    finally:
        # WebView2 can finish writing its own profile after the app exits.
        for attempt in range(15):
            time.sleep(1)
            try:
                shutil.rmtree(temp)
                break
            except OSError:
                if attempt == 14:
                    raise
