#!/bin/sh
set -eu

usage() {
    printf '%s\n' 'Usage: build/test-linux-package.sh --package <path> --expected-version <ver>' >&2
    exit 1
}

pkg=""
expected_version=""

while [ $# -gt 0 ]; do
    case "$1" in
        --package)
            [ $# -ge 2 ] || usage
            pkg="$2"
            shift 2
            ;;
        --expected-version)
            [ $# -ge 2 ] || usage
            expected_version="$2"
            shift 2
            ;;
        --help|-h)
            usage
            ;;
        *)
            printf 'Unknown argument: %s\n' "$1" >&2
            usage
            ;;
    esac
done

[ -n "$pkg" ] && [ -n "$expected_version" ] || usage
[ -f "$pkg" ] || { printf 'Package file not found: %s\n' "$pkg" >&2; exit 1; }

abs_pkg=$(CDPATH='' cd "$(dirname "$pkg")" && pwd)/$(basename "$pkg")
bare_version=${expected_version#v}

case "$abs_pkg" in
    *.deb)
        kind="deb"
        ;;
    *.rpm)
        kind="rpm"
        ;;
    *)
        printf 'Unsupported package extension: %s\n' "$abs_pkg" >&2
        exit 1
        ;;
esac

printf '==> Installing %s\n' "$abs_pkg"
if [ "$kind" = "deb" ]; then
    apt-get update
    DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends "$abs_pkg"
    printf '==> Checking deb dependencies\n'
    meta=$(dpkg-deb -I "$abs_pkg")
    printf '%s\n' "$meta" | grep -F 'libc6 (>= 2.35)'
    printf '%s\n' "$meta" | grep -F 'libasound2t64 | libasound2'
else
    dnf install -y "$abs_pkg"
    printf '==> Checking rpm dependencies\n'
    reqs=$(rpm -qR oxysol)
    printf '%s\n' "$reqs" | grep -F 'alsa-lib'
    printf '%s\n' "$reqs" | grep -E 'glibc >= 2\.35|libc\.so\.6'
fi

printf '==> Checking oxysol --version\n'
ver_out=$(oxysol --version)
printf '%s\n' "$ver_out"
printf '%s\n' "$ver_out" | grep -F "$bare_version"

printf '==> Checking shared libraries\n'
ldd_out=$(ldd /usr/bin/oxysol)
printf '%s\n' "$ldd_out"
if printf '%s\n' "$ldd_out" | grep -F 'not found'; then
    printf '%s\n' 'Missing shared library detected' >&2
    exit 1
fi
printf '%s\n' "$ldd_out" | grep -F 'libasound.so.2'

printf '==> Checking package file list and installed files\n'
if [ "$kind" = "deb" ]; then
    deb_contents=$(dpkg-deb -c "$abs_pkg")
    for path in \
        ./usr/bin/oxysol \
        ./usr/share/applications/oxysol.desktop \
        ./usr/share/icons/hicolor/scalable/apps/oxysol.svg \
        ./usr/share/doc/oxysol/LICENSE \
        ./usr/share/doc/oxysol/README.md \
        ./usr/share/doc/oxysol/THIRD-PARTY-LICENSES.md \
        ./usr/share/fonts/truetype/oxysol/oXySolMono-Regular.ttf \
        ./usr/share/fonts/truetype/oxysol/OFL.txt \
        ./usr/share/fonts/truetype/oxysol/NOTICE.md; do
        if ! printf '%s\n' "$deb_contents" | grep -Fq "$path"; then
            printf 'Missing file in deb archive: %s\n' "$path" >&2
            exit 1
        fi
    done
fi
for path in \
    /usr/bin/oxysol \
    /usr/share/applications/oxysol.desktop \
    /usr/share/icons/hicolor/scalable/apps/oxysol.svg \
    /usr/share/fonts/truetype/oxysol/oXySolMono-Regular.ttf \
    /usr/share/fonts/truetype/oxysol/OFL.txt \
    /usr/share/fonts/truetype/oxysol/NOTICE.md; do
    if [ ! -f "$path" ]; then
        printf 'Missing installed file: %s\n' "$path" >&2
        exit 1
    fi
done
check_docs=1
if [ "$kind" = "deb" ] && grep -qs 'path-exclude=/usr/share/doc/\*' /etc/dpkg/dpkg.cfg.d/*; then
    printf '%s\n' 'Note: dpkg excludes /usr/share/doc/* in this container image; doc files were verified in dpkg-deb -c'
    check_docs=0
fi
if [ "$check_docs" -eq 1 ]; then
    for path in \
        /usr/share/doc/oxysol/LICENSE \
        /usr/share/doc/oxysol/README.md \
        /usr/share/doc/oxysol/THIRD-PARTY-LICENSES.md; do
        if [ ! -f "$path" ]; then
            printf 'Missing installed file: %s\n' "$path" >&2
            exit 1
        fi
    done
fi

printf '==> Ensuring python3 for PTY no-sound-device check\n'
if ! command -v python3 >/dev/null 2>&1; then
    if [ "$kind" = "deb" ]; then
        DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends python3
    else
        dnf install -y python3
    fi
fi

printf '==> Running PTY no-sound-device check (hard timeout 25s)\n'
timeout 25 python3 - <<'PY'
import errno
import fcntl
import os
import pty
import re
import select
import signal
import struct
import sys
import termios
import time

ANSI_RE = re.compile(r"\x1b(?:\][^\x07\x1b]*(?:\x07|\x1b\\)|\[[0-?]*[ -/]*[@-~]|[@-Z\\-_])")
EXPECTED = "no working audio device"
DEADLINE = time.monotonic() + 18.0

def strip_ansi(data: bytes) -> str:
    return ANSI_RE.sub("", data.decode("utf-8", errors="replace"))

def read_for(fd: int, duration: float, chunks: list[bytes]) -> None:
    end = min(time.monotonic() + duration, DEADLINE)
    while time.monotonic() < end:
        timeout = max(0.0, end - time.monotonic())
        ready, _, _ = select.select([fd], [], [], timeout)
        if not ready:
            break
        try:
            data = os.read(fd, 65536)
        except OSError as exc:
            if exc.errno == errno.EIO:
                break
            raise
        if not data:
            break
        chunks.append(data)

def dump_screen(chunks: list[bytes], err_path: str) -> None:
    text = strip_ansi(b"".join(chunks))
    print("--- captured terminal output ---", file=sys.stderr)
    print(text[-4000:], file=sys.stderr)
    print("--- end captured terminal output ---", file=sys.stderr)
    if os.path.exists(err_path):
        with open(err_path, "r", encoding="utf-8", errors="replace") as fh:
            err_text = fh.read()
        print("--- stderr ---", file=sys.stderr)
        print(err_text[:2000], file=sys.stderr)
        print("--- end stderr ---", file=sys.stderr)

env = os.environ.copy()
for key in ("SSH_CONNECTION", "SSH_CLIENT", "SSH_TTY"):
    env.pop(key, None)
env["TERM"] = "xterm-256color"
env["LANG"] = "C.UTF-8"
env["LC_ALL"] = "C.UTF-8"
env["XDG_DATA_HOME"] = "/tmp/oxysol-pty-test-data"
env["XDG_CONFIG_HOME"] = "/tmp/oxysol-pty-test-config"
err_path = "/tmp/oxysol-pty-test.err"

pid, master_fd = pty.fork()
if pid == 0:
    err_fd = os.open(err_path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o644)
    os.dup2(err_fd, 2)
    os.close(err_fd)
    os.execve("/usr/bin/oxysol", ["/usr/bin/oxysol"], env)

fcntl.ioctl(master_fd, termios.TIOCSWINSZ, struct.pack("HHHH", 30, 100, 0, 0))
chunks: list[bytes] = []
try:
    read_for(master_fd, 1.5, chunks)
    for key in (b"j", b"j", b"j", b"j", b"\r"):
        os.write(master_fd, key)
        read_for(master_fd, 0.25, chunks)
    read_for(master_fd, 0.5, chunks)
    for key in (b"]", b"]", b"]"):
        os.write(master_fd, key)
        read_for(master_fd, 0.25, chunks)
    found = False
    while time.monotonic() < DEADLINE:
        read_for(master_fd, 0.4, chunks)
        plain = strip_ansi(b"".join(chunks)).lower()
        if EXPECTED in plain or "sound is unavailable" in plain:
            found = True
            break
    os.write(master_fd, b"\x1b")
    read_for(master_fd, 0.3, chunks)
    os.write(master_fd, b"q")
    read_for(master_fd, 1.0, chunks)
    try:
        waited, status = os.waitpid(pid, os.WNOHANG)
        if waited == 0:
            os.kill(pid, signal.SIGTERM)
            time.sleep(0.3)
            waited, status = os.waitpid(pid, os.WNOHANG)
            if waited == 0:
                os.kill(pid, signal.SIGKILL)
                _, status = os.waitpid(pid, 0)
    except ChildProcessError:
        status = 0
    if not found:
        print("FAIL: screen did not report missing sound device", file=sys.stderr)
        dump_screen(chunks, err_path)
        sys.exit(1)
    exit_code = os.waitstatus_to_exitcode(status)
    if exit_code != 0:
        print(f"FAIL: oxysol exited with code {exit_code}", file=sys.stderr)
        dump_screen(chunks, err_path)
        sys.exit(1)
    print("PASS: oxysol started without a sound device and reported it")
finally:
    try:
        os.close(master_fd)
    except OSError:
        pass
PY

printf '==> Removing oxysol\n'
if [ "$kind" = "deb" ]; then
    DEBIAN_FRONTEND=noninteractive apt-get remove -y oxysol
else
    dnf remove -y oxysol
fi
if [ -e /usr/bin/oxysol ]; then
    printf '%s\n' '/usr/bin/oxysol still exists after package removal' >&2
    exit 1
fi
printf 'PASS: %s verified cleanly\n' "$(basename "$abs_pkg")"
