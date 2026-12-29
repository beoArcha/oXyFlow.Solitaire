#!/bin/sh
set -eu

usage() {
    printf '%s\n' 'Usage: build/test-linux-package.sh --package <path> --expected-version <ver> [--fonts-manifest <path>] [--settings-locale <path>]' >&2
    exit 1
}

pkg=""
expected_version=""
fonts_manifest=""
settings_locale=""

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
        --fonts-manifest)
            [ $# -ge 2 ] || usage
            fonts_manifest="$2"
            shift 2
            ;;
        --settings-locale)
            [ $# -ge 2 ] || usage
            settings_locale="$2"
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
script_dir=$(CDPATH='' cd "$(dirname "$0")" && pwd)
if [ -z "$fonts_manifest" ]; then
    fonts_manifest="$script_dir/../packaging/fonts/fonts.tsv"
fi
if [ -z "$settings_locale" ]; then
    settings_locale="$script_dir/../locales/en-US/settings.toml"
fi
[ -f "$fonts_manifest" ] || { printf 'Font manifest not found: %s\n' "$fonts_manifest" >&2; exit 1; }
[ -f "$settings_locale" ] || { printf 'Settings locale file not found: %s\n' "$settings_locale" >&2; exit 1; }

tab=$(printf '\t')
cr=$(printf '\r')
font_entries=$(mktemp "${TMPDIR:-/tmp}/oxysol-font-entries.XXXXXX")
font_hashes=$(mktemp "${TMPDIR:-/tmp}/oxysol-font-hashes.XXXXXX")
unrelated_font="/usr/share/fonts/truetype/oxysol/oxysol-ci-unrelated.ttf"
cleanup() {
    rm -f "$font_entries" "$font_hashes" "$unrelated_font"
}
trap cleanup EXIT INT TERM

font_count=0
line_no=0
while IFS= read -r raw || [ -n "$raw" ]; do
    line_no=$(( line_no + 1 ))
    line=${raw%"$cr"}
    case "$line" in
        ""|\#*) continue ;;
    esac
    IFS="$tab" read -r f_file f_family f_reg f_src f_arch f_extra <<EOF
$line
EOF
    if [ -n "${f_extra:-}" ] || [ -z "${f_file:-}" ] || [ -z "${f_family:-}" ] || [ -z "${f_reg:-}" ] || [ -z "${f_src:-}" ] || [ -z "${f_arch:-}" ]; then
        printf '%s:%s: expected 5 non-empty tab-separated columns.\n' "$fonts_manifest" "$line_no" >&2
        exit 1
    fi
    printf '%s\t%s\n' "$f_file" "$f_family" >> "$font_entries"
    font_count=$(( font_count + 1 ))
done < "$fonts_manifest"
[ "$font_count" -gt 0 ] || { printf '%s: font list contains no entries.\n' "$fonts_manifest" >&2; exit 1; }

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
        ./usr/share/fonts/truetype/oxysol/OFL.txt \
        ./usr/share/fonts/truetype/oxysol/NOTICE.md; do
        if ! printf '%s\n' "$deb_contents" | grep -Fq "$path"; then
            printf 'Missing file in deb archive: %s\n' "$path" >&2
            exit 1
        fi
    done
    while IFS="$tab" read -r f_file _f_family; do
        path="./usr/share/fonts/truetype/oxysol/$f_file"
        if ! printf '%s\n' "$deb_contents" | grep -Fq "$path"; then
            printf 'Missing font file in deb archive: %s\n' "$path" >&2
            exit 1
        fi
    done < "$font_entries"
fi
for path in \
    /usr/bin/oxysol \
    /usr/share/applications/oxysol.desktop \
    /usr/share/icons/hicolor/scalable/apps/oxysol.svg \
    /usr/share/fonts/truetype/oxysol/OFL.txt \
    /usr/share/fonts/truetype/oxysol/NOTICE.md; do
    if [ ! -f "$path" ]; then
        printf 'Missing installed file: %s\n' "$path" >&2
        exit 1
    fi
done
while IFS="$tab" read -r f_file _f_family; do
    path="/usr/share/fonts/truetype/oxysol/$f_file"
    if [ ! -f "$path" ]; then
        printf 'Missing installed font file: %s\n' "$path" >&2
        exit 1
    fi
done < "$font_entries"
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
timeout 25 python3 - "$settings_locale" <<'PY'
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

def load_no_device_message(path: str) -> str:
    section = ""
    with open(path, "r", encoding="utf-8") as fh:
        for raw in fh:
            line = raw.strip()
            if not line or line.startswith("#"):
                continue
            if line.startswith("[") and line.endswith("]"):
                section = line[1:-1].strip()
                continue
            if section == "audio":
                match = re.match(r'^no_device\s*=\s*"((?:[^"\\]|\\.)*)"\s*$', line)
                if match:
                    text = match.group(1).replace(r'\"', '"').replace(r"\\", "\\")
                    return " ".join(text.lower().split())
    raise SystemExit(f"FAIL: missing [audio] no_device in {path}")

ROWS = 30
COLS = 100
TOKEN_RE = re.compile(r"\x1b(?:\][^\x07\x1b]*(?:\x07|\x1b\\)|\[([0-?]*)[ -/]*([@-~])|[@-Z\\-_])")
EXPECTED = load_no_device_message(sys.argv[1])
NEXT_TAB = b"]"
DEADLINE = time.monotonic() + 18.0

class Screen:
    def __init__(self, rows: int, cols: int) -> None:
        self.rows = rows
        self.cols = cols
        self.grid = [[" "] * cols for _ in range(rows)]
        self.r = 0
        self.c = 0

    def feed(self, text: str) -> None:
        pos = 0
        for match in TOKEN_RE.finditer(text):
            self._write(text[pos:match.start()])
            params, final = match.group(1), match.group(2)
            if final is not None:
                self._csi(params or "", final)
            pos = match.end()
        self._write(text[pos:])

    def _write(self, chunk: str) -> None:
        for ch in chunk:
            if ch == "\r":
                self.c = 0
            elif ch == "\n":
                self.r = min(self.rows - 1, self.r + 1)
            elif ch == "\b":
                self.c = max(0, self.c - 1)
            elif ord(ch) >= 32 and self.r < self.rows and self.c < self.cols:
                self.grid[self.r][self.c] = ch
                self.c = min(self.cols - 1, self.c + 1)

    def _csi(self, params: str, final: str) -> None:
        if params.startswith("?"):
            return
        nums = [int(p) if p.isdigit() else 0 for p in params.split(";")] if params else []
        n = nums[0] if nums and nums[0] > 0 else 1
        if final in ("H", "f"):
            self.r = max(0, min(self.rows - 1, (nums[0] if len(nums) >= 1 and nums[0] > 0 else 1) - 1))
            self.c = max(0, min(self.cols - 1, (nums[1] if len(nums) >= 2 and nums[1] > 0 else 1) - 1))
        elif final == "A":
            self.r = max(0, self.r - n)
        elif final == "B":
            self.r = min(self.rows - 1, self.r + n)
        elif final == "C":
            self.c = min(self.cols - 1, self.c + n)
        elif final == "D":
            self.c = max(0, self.c - n)
        elif final == "G":
            self.c = max(0, min(self.cols - 1, n - 1))
        elif final == "J" and (nums and nums[0] == 2):
            self.grid = [[" "] * self.cols for _ in range(self.rows)]
            self.r = self.c = 0
        elif final == "K":
            mode = nums[0] if nums else 0
            if mode == 0:
                for col in range(self.c, self.cols):
                    self.grid[self.r][col] = " "
            elif mode == 2:
                self.grid[self.r] = [" "] * self.cols

    def text(self) -> str:
        return "\n".join("".join(row).rstrip() for row in self.grid)

def read_for(fd: int, duration: float, screen: Screen) -> None:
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
        screen.feed(data.decode("utf-8", errors="replace"))

def shows_expected(screen: Screen) -> bool:
    return EXPECTED in " ".join(screen.text().lower().split())

def dump_screen(screen: Screen, err_path: str) -> None:
    print("--- captured terminal screen ---", file=sys.stderr)
    print(screen.text(), file=sys.stderr)
    print("--- end captured terminal screen ---", file=sys.stderr)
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

fcntl.ioctl(master_fd, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLS, 0, 0))
screen = Screen(ROWS, COLS)
try:
    read_for(master_fd, 1.5, screen)
    for key in (b"j", b"j", b"j", b"j", b"\r"):
        os.write(master_fd, key)
        read_for(master_fd, 0.25, screen)
    read_for(master_fd, 0.5, screen)
    found = shows_expected(screen)
    while not found and time.monotonic() < DEADLINE:
        os.write(master_fd, NEXT_TAB)
        read_for(master_fd, 0.4, screen)
        found = shows_expected(screen)
    os.write(master_fd, b"q")
    read_for(master_fd, 0.4, screen)
    os.write(master_fd, b"\x1b[D")
    read_for(master_fd, 0.2, screen)
    os.write(master_fd, b"\r")
    read_for(master_fd, 1.5, screen)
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
        dump_screen(screen, err_path)
        sys.exit(1)
    exit_code = os.waitstatus_to_exitcode(status)
    if exit_code != 0:
        print(f"FAIL: oxysol exited with code {exit_code}", file=sys.stderr)
        dump_screen(screen, err_path)
        sys.exit(1)
    print("PASS: oxysol started without a sound device and reported it")
finally:
    try:
        os.close(master_fd)
    except OSError:
        pass
PY

printf '==> Checking upgrade keeps and replaces owned font files\n'
: > "$font_hashes"
while IFS="$tab" read -r f_file _f_family; do
    path="/usr/share/fonts/truetype/oxysol/$f_file"
    sha=$(sha256sum "$path" | awk '{ print $1 }')
    printf '%s\t%s\n' "$f_file" "$sha" >> "$font_hashes"
    printf 'older-font-placeholder' > "$path"
done < "$font_entries"
if [ "$kind" = "deb" ]; then
    DEBIAN_FRONTEND=noninteractive apt-get install -y --reinstall --no-install-recommends "$abs_pkg"
else
    dnf reinstall -y "$abs_pkg"
fi
while IFS="$tab" read -r f_file expected_sha; do
    path="/usr/share/fonts/truetype/oxysol/$f_file"
    if [ ! -f "$path" ]; then
        printf 'Font file missing after upgrade/reinstall: %s\n' "$path" >&2
        exit 1
    fi
    actual_sha=$(sha256sum "$path" | awk '{ print $1 }')
    if [ "$actual_sha" != "$expected_sha" ]; then
        printf 'Font file not replaced during upgrade/reinstall: %s\n' "$path" >&2
        exit 1
    fi
done < "$font_hashes"

printf '==> Checking fontconfig cache after install\n'
if ! command -v fc-list >/dev/null 2>&1; then
    if [ "$kind" = "deb" ]; then
        DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends fontconfig
    else
        dnf install -y fontconfig
    fi
fi
fc-cache -f
while IFS="$tab" read -r _f_file f_family; do
    if ! fc-list : family | tr ',' '\n' | grep -Fxq "$f_family"; then
        printf 'Font family missing from fc-list after install: %s\n' "$f_family" >&2
        exit 1
    fi
done < "$font_entries"

printf '==> Removing oxysol and verifying unrelated font survives\n'
printf 'keep-unrelated-font' > "$unrelated_font"
if [ "$kind" = "deb" ]; then
    DEBIAN_FRONTEND=noninteractive apt-get remove -y oxysol
else
    dnf remove -y oxysol
fi
if [ -e /usr/bin/oxysol ]; then
    printf '%s\n' '/usr/bin/oxysol still exists after package removal' >&2
    exit 1
fi
for path in /usr/share/fonts/truetype/oxysol/OFL.txt /usr/share/fonts/truetype/oxysol/NOTICE.md; do
    if [ -e "$path" ]; then
        printf 'Owned font metadata file still exists after removal: %s\n' "$path" >&2
        exit 1
    fi
done
while IFS="$tab" read -r f_file f_family; do
    path="/usr/share/fonts/truetype/oxysol/$f_file"
    if [ -e "$path" ]; then
        printf 'Owned font file still exists after removal: %s\n' "$path" >&2
        exit 1
    fi
    if fc-list : family | tr ',' '\n' | grep -Fxq "$f_family"; then
        printf 'Font family still present in fc-list after removal: %s\n' "$f_family" >&2
        exit 1
    fi
done < "$font_entries"
if [ ! -f "$unrelated_font" ]; then
    printf 'Unrelated file was deleted by package removal: %s\n' "$unrelated_font" >&2
    exit 1
fi
rm -f "$unrelated_font"
rmdir /usr/share/fonts/truetype/oxysol 2>/dev/null || true
printf 'PASS: %s verified cleanly\n' "$(basename "$abs_pkg")"
