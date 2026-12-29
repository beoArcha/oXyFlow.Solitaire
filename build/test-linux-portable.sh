#!/bin/sh
set -eu

usage() {
    printf '%s\n' 'Usage: build/test-linux-portable.sh --archive <path> --expected-version <ver> [--fonts-manifest <path>]' >&2
    exit 1
}

archive=""
expected_version=""
fonts_manifest=""

while [ $# -gt 0 ]; do
    case "$1" in
        --archive)
            [ $# -ge 2 ] || usage
            archive="$2"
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
        --help|-h)
            usage
            ;;
        *)
            printf 'Unknown argument: %s\n' "$1" >&2
            usage
            ;;
    esac
done

[ -n "$archive" ] && [ -n "$expected_version" ] || usage
[ -f "$archive" ] || { printf 'Archive file not found: %s\n' "$archive" >&2; exit 1; }
case "$archive" in
    *.tar.gz) ;;
    *)
        printf 'Unsupported archive extension: %s\n' "$archive" >&2
        exit 1
        ;;
esac
if [ -z "$fonts_manifest" ]; then
    script_dir=$(CDPATH='' cd "$(dirname "$0")" && pwd)
    fonts_manifest="$script_dir/../packaging/fonts/fonts.tsv"
fi
[ -f "$fonts_manifest" ] || { printf 'Font manifest not found: %s\n' "$fonts_manifest" >&2; exit 1; }

tab=$(printf '\t')
cr=$(printf '\r')
work_dir=$(mktemp -d "${TMPDIR:-/tmp}/oxysol-portable-test.XXXXXX")
font_entries="$work_dir/font-entries.tsv"
extract_dir="$work_dir/extract"
xdg_data="$work_dir/xdg-data"
xdg_config="$work_dir/xdg-config"
err_path="$work_dir/pty.err"
cleanup() {
    rm -rf "$work_dir"
}
trap cleanup EXIT INT TERM

mkdir -p "$extract_dir" "$xdg_data" "$xdg_config"
: > "$font_entries"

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
    printf '%s\n' "$f_file" >> "$font_entries"
    font_count=$(( font_count + 1 ))
done < "$fonts_manifest"
[ "$font_count" -gt 0 ] || { printf '%s: font list contains no entries.\n' "$fonts_manifest" >&2; exit 1; }

bare_version=${expected_version#v}
printf '==> Testing portable archive %s on %s\n' "$(basename "$archive")" "$(uname -m)"
if [ -f /etc/os-release ]; then
    grep -E '^(PRETTY_NAME|ID)=' /etc/os-release || true
fi

printf '==> Extracting archive\n'
tar -xzf "$archive" -C "$extract_dir"
bin_path=$(find "$extract_dir" -type f -name oxysol | LC_ALL=C sort | sed -n '1p')
[ -n "$bin_path" ] || { printf '%s\n' 'Portable archive is missing oxysol binary' >&2; exit 1; }
[ -x "$bin_path" ] || { printf 'oxysol binary is not executable: %s\n' "$bin_path" >&2; exit 1; }
app_dir=$(dirname "$bin_path")

printf '==> Checking portable archive files and oxysol.portable marker\n'
for rel in \
    oxysol.portable \
    README.md \
    LICENSE \
    THIRD-PARTY-LICENSES.md \
    fonts.sh \
    fonts/OFL.txt \
    fonts/NOTICE.md \
    fonts/fonts.tsv; do
    if [ ! -f "$app_dir/$rel" ]; then
        printf 'Missing file in portable archive: %s\n' "$rel" >&2
        exit 1
    fi
done
if [ ! -s "$app_dir/oxysol.portable" ]; then
    printf '%s\n' 'oxysol.portable marker is empty' >&2
    exit 1
fi
while IFS= read -r f_file; do
    if [ ! -f "$app_dir/fonts/$f_file" ]; then
        printf 'Missing font file in portable archive: fonts/%s\n' "$f_file" >&2
        exit 1
    fi
done < "$font_entries"

if command -v ldd >/dev/null 2>&1; then
    printf '==> Checking binary is not linked against glibc\n'
    ldd_out=$(ldd "$bin_path" 2>&1 || true)
    printf '%s\n' "$ldd_out"
    if printf '%s\n' "$ldd_out" | grep -Eq 'libc\.so\.6|ld-linux|not found'; then
        printf '%s\n' 'Unexpected glibc or missing dynamic library dependency in static portable binary' >&2
        exit 1
    fi
fi

printf '==> Checking oxysol --version\n'
ver_out=$("$bin_path" --version)
printf '%s\n' "$ver_out"
printf '%s\n' "$ver_out" | grep -F "$bare_version"

printf '==> Ensuring python3 for PTY startup check\n'
if ! command -v python3 >/dev/null 2>&1; then
    if command -v apk >/dev/null 2>&1; then
        apk add --no-cache python3
    elif command -v apt-get >/dev/null 2>&1; then
        DEBIAN_FRONTEND=noninteractive apt-get update
        DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends python3
    elif command -v dnf >/dev/null 2>&1; then
        dnf install -y python3
    else
        printf '%s\n' 'python3 is required for the PTY check' >&2
        exit 1
    fi
fi

printf '==> Running PTY portable startup check (hard timeout 25s)\n'
timeout 25 python3 - "$bin_path" "$xdg_data" "$xdg_config" "$err_path" <<'PY'
import errno
import fcntl
import os
import pty
import select
import signal
import struct
import sys
import termios
import time

bin_path, xdg_data, xdg_config, err_path = sys.argv[1:5]
ROWS = 30
COLS = 100
DEADLINE = time.monotonic() + 18.0


def read_for(fd: int, duration: float) -> int:
    total = 0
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
        total += len(data)
    return total


def write_best_effort(fd: int, payload: bytes) -> None:
    try:
        os.write(fd, payload)
    except OSError as exc:
        if exc.errno != errno.EIO:
            raise


def dump_stderr(path: str) -> None:
    if os.path.exists(path):
        with open(path, "r", encoding="utf-8", errors="replace") as fh:
            text = fh.read()
        if text:
            print("--- stderr ---", file=sys.stderr)
            print(text[:2000], file=sys.stderr)
            print("--- end stderr ---", file=sys.stderr)


env = os.environ.copy()
for key in ("SSH_CONNECTION", "SSH_CLIENT", "SSH_TTY", "OXYSOL_HOME"):
    env.pop(key, None)
env["TERM"] = "xterm-256color"
env["LANG"] = "C.UTF-8"
env["LC_ALL"] = "C.UTF-8"
env["XDG_DATA_HOME"] = xdg_data
env["XDG_CONFIG_HOME"] = xdg_config

pid, master_fd = pty.fork()
if pid == 0:
    err_fd = os.open(err_path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o644)
    os.dup2(err_fd, 2)
    os.close(err_fd)
    os.execve(bin_path, [bin_path], env)

fcntl.ioctl(master_fd, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLS, 0, 0))
try:
    bytes_read = read_for(master_fd, 1.5)
    write_best_effort(master_fd, b"q")
    bytes_read += read_for(master_fd, 0.4)
    write_best_effort(master_fd, b"\x1b[D")
    bytes_read += read_for(master_fd, 0.2)
    write_best_effort(master_fd, b"\r")
    bytes_read += read_for(master_fd, 1.5)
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
    if bytes_read == 0:
        print("FAIL: oxysol produced no output in PTY", file=sys.stderr)
        dump_stderr(err_path)
        sys.exit(1)
    exit_code = os.waitstatus_to_exitcode(status)
    if exit_code != 0:
        print(f"FAIL: oxysol exited with code {exit_code}", file=sys.stderr)
        dump_stderr(err_path)
        sys.exit(1)
    print(f"PASS: oxysol started in PTY ({bytes_read} bytes) and exited cleanly")
finally:
    try:
        os.close(master_fd)
    except OSError:
        pass
PY

printf '==> Checking portable data directory next to executable\n'
for data_file in "$app_dir/data/oxysol.db" "$app_dir/data/oxysol.log"; do
    if [ ! -s "$data_file" ]; then
        printf 'Expected non-empty portable data file missing: %s\n' "$data_file" >&2
        exit 1
    fi
done
if ! grep -Fq 'portable' "$app_dir/data/oxysol.log"; then
    printf '%s\n' 'oxysol.log did not record portable storage mode' >&2
    cat "$app_dir/data/oxysol.log" >&2
    exit 1
fi
if [ -n "$(find "$xdg_data" -mindepth 1)" ]; then
    printf '%s\n' 'Portable run unexpectedly wrote into XDG_DATA_HOME' >&2
    find "$xdg_data" -mindepth 1 >&2
    exit 1
fi
printf 'PASS: %s verified cleanly\n' "$(basename "$archive")"
