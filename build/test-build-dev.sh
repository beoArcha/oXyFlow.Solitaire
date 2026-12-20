#!/bin/sh
# Run build-dev.sh with a stand-in cargo that records its calls, then check
# that a missing cargo is named in the error.
set -eu

cd "$(dirname "$0")/.."
fake_dir="$(mktemp -d)"
trap 'rm -rf "$fake_dir"' EXIT
record="$fake_dir/calls.txt"
cat > "$fake_dir/cargo" <<STUB
#!/bin/sh
printf '%s\n' "\$*" >> "$record"
STUB
chmod +x "$fake_dir/cargo"

PATH="$fake_dir:$PATH" sh build/build-dev.sh
grep -Fx 'build -p oxysol-mcp --target-dir target/mcp-server' "$record"
grep -Fx 'build --no-default-features --features dev-bridge --target-dir target/mcp' "$record"
[ "$(grep -c '' "$record")" = "2" ]

status=0
output="$(PATH=/usr/bin:/bin sh build/build-dev.sh 2>&1)" || status=$?
[ "$status" -ne 0 ]
printf '%s\n' "$output" | grep -q 'cargo'
