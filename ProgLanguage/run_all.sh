#!/usr/bin/env bash
# Build the C, Rust, Go, and Blood programs, time every implementation with
# the shell `time` builtin, and write the results to status.html.
#
# Usage:
#   ./run_all.sh           build, time, and write status.html
#   ./run_all.sh --clean   remove generated executables and temporary files
#
# Tool overrides (environment): CC, RUSTC, GO, BLOOD_BIN, PYTHON, PYPY, NODE.

set -uo pipefail
export LC_ALL=C

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR" || exit 1

HTML_FILE="$SCRIPT_DIR/status.html"
TMP_ROOT="$SCRIPT_DIR/.primes_status_tmp"

usage() {
  cat <<'EOF'
Usage: ./run_all.sh [--clean]

Builds the C, Rust, Go, and Blood programs, times every implementation
(C, Rust, Go, Blood, CPython, PyPy, and TypeScript/Node.js) with the shell
time builtin, and writes the results to status.html.

Options:
  --clean      Remove generated executables and temporary files, then exit.
               status.html is kept.
  -h, --help   Show this help.

Command overrides: CC, RUSTC, GO, BLOOD_BIN, PYTHON, PYPY, NODE.
EOF
}

if [ "$#" -gt 1 ]; then
  echo "error: expected at most one argument" >&2
  usage >&2
  exit 2
fi

CLEAN=0
case "${1:-}" in
  "")
    ;;
  --clean)
    CLEAN=1
    ;;
  -h|--help)
    usage
    exit 0
    ;;
  *)
    echo "error: unknown argument: $1" >&2
    usage >&2
    exit 2
    ;;
esac

if [ "$CLEAN" -eq 1 ]; then
  removed=0
  for path in \
    "$SCRIPT_DIR/primes_1_to_100" \
    "$SCRIPT_DIR/primes_1_to_100_rust" \
    "$SCRIPT_DIR/primes_1_to_100_go" \
    "$SCRIPT_DIR/blood_primes/blood_primes" \
    "$SCRIPT_DIR/blood_primes/.blood" \
    "$SCRIPT_DIR/__pycache__" \
    "$SCRIPT_DIR/blood_primes/__pycache__" \
    "$TMP_ROOT"
  do
    if [ -e "$path" ] || [ -L "$path" ]; then
      rm -rf "$path"
      printf 'removed %s\n' "${path#$SCRIPT_DIR/}"
      removed=1
    fi
  done
  if [ "$removed" -eq 0 ]; then
    echo "Nothing to clean."
  else
    echo "Clean complete. status.html was kept."
  fi
  exit 0
fi

# Make a locally installed Blood CLI visible when it is not on PATH.
if [ -d "$HOME/.blood/bin" ]; then
  case ":$PATH:" in
    *":$HOME/.blood/bin:"*) ;;
    *) PATH="$HOME/.blood/bin:$PATH"; export PATH ;;
  esac
fi

CC_BIN="${CC:-cc}"
RUSTC_BIN="${RUSTC:-rustc}"
GO_BIN="${GO:-go}"
BLOOD_BIN="${BLOOD_BIN:-blood}"
PYTHON_BIN="${PYTHON:-python3}"
PYPY_BIN="${PYPY:-pypy3}"
NODE_BIN="${NODE:-node}"

mkdir -p "$TMP_ROOT" || { echo "error: cannot create $TMP_ROOT" >&2; exit 1; }
TMP_DIR="$(mktemp -d "$TMP_ROOT/run.XXXXXX")" || {
  echo "error: cannot create a temporary directory" >&2
  exit 1
}

cleanup_tmp() {
  rm -rf "$TMP_DIR"
  rmdir "$TMP_ROOT" 2>/dev/null || true
}
trap cleanup_tmp EXIT

RESULTS="$TMP_DIR/results.tsv"
: > "$RESULTS"

one_line() {
  tr '\n\r\t' '   ' | sed -e 's/  */ /g' -e 's/^ //' -e 's/ $//' | cut -c1-240
}

or_dash() {
  if [ -n "$1" ]; then
    printf '%s' "$1"
  else
    printf '%s' "-"
  fi
}

html_escape() {
  printf '%s' "$1" | sed \
    -e 's/&/\&amp;/g' \
    -e 's/</\&lt;/g' \
    -e 's/>/\&gt;/g' \
    -e 's/"/\&quot;/g'
}

file_size() {
  if [ -f "$1" ]; then
    stat -f%z "$1" 2>/dev/null || stat -c%s "$1" 2>/dev/null || wc -c < "$1" | tr -d ' '
  else
    printf '%s' ""
  fi
}

human_size() {
  awk -v bytes="$1" 'BEGIN {
    if (bytes >= 1048576) printf "%.1f MB", bytes / 1048576
    else if (bytes >= 1024) printf "%.1f KB", bytes / 1024
    else printf "%d B", bytes
  }'
}

tool_version() {
  local cmd="$1"
  shift
  if command -v "$cmd" >/dev/null 2>&1; then
    "$cmd" "$@" 2>&1 | head -n 1
  else
    printf 'not found'
  fi
}

TIMEFORMAT=$'real\t%R\nuser\t%U\nsys\t%S'

# Append one row to the results TSV. Fields:
# label, artifact, kind, build, exec_size, source_size, real, user, sys, cpu,
# output, note. Empty values are stored as "-" so tab-separated reads keep
# every column.
record() {
  local label artifact kind build exec_size source_size real user sys cpu output note

  label=$(printf '%s' "$1" | one_line)
  artifact=$(printf '%s' "$2" | one_line)
  kind="$3"
  build="$4"
  exec_size="$5"
  source_size="$6"
  real="$7"
  user="$8"
  sys="$9"
  cpu="${10}"
  output="${11}"
  note=$(printf '%s' "${12:-}" | one_line)

  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
    "$(or_dash "$label")" \
    "$(or_dash "$artifact")" \
    "$(or_dash "$kind")" \
    "$(or_dash "$build")" \
    "$(or_dash "$exec_size")" \
    "$(or_dash "$source_size")" \
    "$(or_dash "$real")" \
    "$(or_dash "$user")" \
    "$(or_dash "$sys")" \
    "$(or_dash "$cpu")" \
    "$(or_dash "$output")" \
    "$(or_dash "$note")" >> "$RESULTS"
}

# Run a command under the shell time builtin and record the result.
run_case() {
  local slug="$1" label="$2" artifact="$3" kind="$4" build="$5"
  local exec_size="$6" source_size="$7"
  shift 7

  local out="$TMP_DIR/$slug.out"
  local err="$TMP_DIR/$slug.err"
  local timing="$TMP_DIR/$slug.time"
  local status=0 real user sys cpu output note errtxt

  { time "$@" >"$out" 2>"$err"; } 2>"$timing" || status=$?

  real=$(awk -F'\t' '$1 == "real" { print $2; exit }' "$timing")
  user=$(awk -F'\t' '$1 == "user" { print $2; exit }' "$timing")
  sys=$(awk -F'\t' '$1 == "sys" { print $2; exit }' "$timing")

  cpu=""
  if [ -n "$real" ]; then
    cpu=$(awk -v u="${user:-0}" -v s="${sys:-0}" 'BEGIN { printf "%.3f", u + s }')
  fi

  if [ "$status" -eq 0 ] && cmp -s "$out" "$EXPECTED"; then
    output="PASS"
    note=""
  else
    output="FAIL"
    if [ "$status" -ne 0 ]; then
      note="exit status $status"
    else
      note="stdout differs from expected"
    fi
  fi

  if [ -s "$err" ]; then
    errtxt=$(one_line < "$err")
    if [ -n "$errtxt" ]; then
      if [ -n "$note" ]; then
        note="$note; stderr: $errtxt"
      else
        note="stderr: $errtxt"
      fi
    fi
  fi

  record "$label" "$artifact" "$kind" "$build" "$exec_size" "$source_size" \
    "$real" "$user" "$sys" "$cpu" "$output" "$note"
}

# Build result + executable path for a compiled program.
native_run() {
  local slug="$1" label="$2" artifact="$3" exe="$4" build="$5" build_note="$6"
  local size

  if [ "$build" != "OK" ]; then
    record "$label" "$artifact" "native" "FAIL" "" "" "" "" "" "" "SKIP" "$build_note"
    return
  fi
  if [ ! -x "$exe" ]; then
    record "$label" "$artifact" "native" "FAIL" "" "" "" "" "" "" "SKIP" \
      "executable not found: $exe"
    return
  fi

  size=$(file_size "$exe")
  run_case "$slug" "$label" "$artifact" "native" "OK" "$size" "" "$exe"
}

# Interpreter + script for Python, PyPy, and Node.js.
script_run() {
  local slug="$1" label="$2" artifact="$3" interpreter="$4" script="$5"
  local size

  if ! command -v "$interpreter" >/dev/null 2>&1; then
    record "$label" "$artifact" "script" "N/A" "" "" "" "" "" "" "SKIP" \
      "interpreter not found: $interpreter"
    return
  fi
  if [ ! -f "$script" ]; then
    record "$label" "$artifact" "script" "N/A" "" "" "" "" "" "" "SKIP" \
      "source file missing: $script"
    return
  fi

  size=$(file_size "$script")
  run_case "$slug" "$label" "$artifact" "script" "N/A" "" "$size" "$interpreter" "$script"
}

EXPECTED="$TMP_DIR/expected.txt"
cat > "$EXPECTED" <<'EOF'
Prime numbers from 1 to 5000:
2 3 5 7 11 13 17 19 23 29 31 37 41 43 47 53 59 61 67 71 73 79 83 89 97 101 103 107 109 113 127 131 137 139 149 151 157 163 167 173 179 181 191 193 197 199 211 223 227 229 233 239 241 251 257 263 269 271 277 281 283 293 307 311 313 317 331 337 347 349 353 359 367 373 379 383 389 397 401 409 419 421 431 433 439 443 449 457 461 463 467 479 487 491 499 503 509 521 523 541 547 557 563 569 571 577 587 593 599 601 607 613 617 619 631 641 643 647 653 659 661 673 677 683 691 701 709 719 727 733 739 743 751 757 761 769 773 787 797 809 811 821 823 827 829 839 853 857 859 863 877 881 883 887 907 911 919 929 937 941 947 953 967 971 977 983 991 997 1009 1013 1019 1021 1031 1033 1039 1049 1051 1061 1063 1069 1087 1091 1093 1097 1103 1109 1117 1123 1129 1151 1153 1163 1171 1181 1187 1193 1201 1213 1217 1223 1229 1231 1237 1249 1259 1277 1279 1283 1289 1291 1297 1301 1303 1307 1319 1321 1327 1361 1367 1373 1381 1399 1409 1423 1427 1429 1433 1439 1447 1451 1453 1459 1471 1481 1483 1487 1489 1493 1499 1511 1523 1531 1543 1549 1553 1559 1567 1571 1579 1583 1597 1601 1607 1609 1613 1619 1621 1627 1637 1657 1663 1667 1669 1693 1697 1699 1709 1721 1723 1733 1741 1747 1753 1759 1777 1783 1787 1789 1801 1811 1823 1831 1847 1861 1867 1871 1873 1877 1879 1889 1901 1907 1913 1931 1933 1949 1951 1973 1979 1987 1993 1997 1999 2003 2011 2017 2027 2029 2039 2053 2063 2069 2081 2083 2087 2089 2099 2111 2113 2129 2131 2137 2141 2143 2153 2161 2179 2203 2207 2213 2221 2237 2239 2243 2251 2267 2269 2273 2281 2287 2293 2297 2309 2311 2333 2339 2341 2347 2351 2357 2371 2377 2381 2383 2389 2393 2399 2411 2417 2423 2437 2441 2447 2459 2467 2473 2477 2503 2521 2531 2539 2543 2549 2551 2557 2579 2591 2593 2609 2617 2621 2633 2647 2657 2659 2663 2671 2677 2683 2687 2689 2693 2699 2707 2711 2713 2719 2729 2731 2741 2749 2753 2767 2777 2789 2791 2797 2801 2803 2819 2833 2837 2843 2851 2857 2861 2879 2887 2897 2903 2909 2917 2927 2939 2953 2957 2963 2969 2971 2999 3001 3011 3019 3023 3037 3041 3049 3061 3067 3079 3083 3089 3109 3119 3121 3137 3163 3167 3169 3181 3187 3191 3203 3209 3217 3221 3229 3251 3253 3257 3259 3271 3299 3301 3307 3313 3319 3323 3329 3331 3343 3347 3359 3361 3371 3373 3389 3391 3407 3413 3433 3449 3457 3461 3463 3467 3469 3491 3499 3511 3517 3527 3529 3533 3539 3541 3547 3557 3559 3571 3581 3583 3593 3607 3613 3617 3623 3631 3637 3643 3659 3671 3673 3677 3691 3697 3701 3709 3719 3727 3733 3739 3761 3767 3769 3779 3793 3797 3803 3821 3823 3833 3847 3851 3853 3863 3877 3881 3889 3907 3911 3917 3919 3923 3929 3931 3943 3947 3967 3989 4001 4003 4007 4013 4019 4021 4027 4049 4051 4057 4073 4079 4091 4093 4099 4111 4127 4129 4133 4139 4153 4157 4159 4177 4201 4211 4217 4219 4229 4231 4241 4243 4253 4259 4261 4271 4273 4283 4289 4297 4327 4337 4339 4349 4357 4363 4373 4391 4397 4409 4421 4423 4441 4447 4451 4457 4463 4481 4483 4493 4507 4513 4517 4519 4523 4547 4549 4561 4567 4583 4591 4597 4603 4621 4637 4639 4643 4649 4651 4657 4663 4673 4679 4691 4703 4721 4723 4729 4733 4751 4759 4783 4787 4789 4793 4799 4801 4813 4817 4831 4861 4871 4877 4889 4903 4909 4919 4931 4933 4937 4943 4951 4957 4967 4969 4973 4987 4993 4999
EOF

# ---------------------------------------------------------------- C
build_status="FAIL"
build_note=""
if [ ! -f "primes_1_to_100.c" ]; then
  build_note="source file missing: primes_1_to_100.c"
elif ! command -v "$CC_BIN" >/dev/null 2>&1; then
  build_note="compiler not found: $CC_BIN"
elif "$CC_BIN" -std=c17 -Wall -Wextra -Wpedantic -O2 \
    primes_1_to_100.c -o primes_1_to_100 >"$TMP_DIR/build_c.log" 2>&1; then
  build_status="OK"
else
  build_note=$(one_line < "$TMP_DIR/build_c.log")
  [ -n "$build_note" ] || build_note="compilation failed"
fi
native_run "c" "C" "primes_1_to_100" "./primes_1_to_100" \
  "$build_status" "$build_note"

# ---------------------------------------------------------------- Rust
build_status="FAIL"
build_note=""
if [ ! -f "primes_1_to_100.rs" ]; then
  build_note="source file missing: primes_1_to_100.rs"
elif ! command -v "$RUSTC_BIN" >/dev/null 2>&1; then
  build_note="compiler not found: $RUSTC_BIN"
elif "$RUSTC_BIN" --edition 2021 -O \
    primes_1_to_100.rs -o primes_1_to_100_rust >"$TMP_DIR/build_rust.log" 2>&1; then
  build_status="OK"
else
  build_note=$(one_line < "$TMP_DIR/build_rust.log")
  [ -n "$build_note" ] || build_note="compilation failed"
fi
native_run "rust" "Rust" "primes_1_to_100_rust" "./primes_1_to_100_rust" \
  "$build_status" "$build_note"

# ---------------------------------------------------------------- Go
build_status="FAIL"
build_note=""
if [ ! -f "primes_1_to_100.go" ]; then
  build_note="source file missing: primes_1_to_100.go"
elif ! command -v "$GO_BIN" >/dev/null 2>&1; then
  build_note="compiler not found: $GO_BIN"
elif "$GO_BIN" build -trimpath \
    -o primes_1_to_100_go primes_1_to_100.go >"$TMP_DIR/build_go.log" 2>&1; then
  build_status="OK"
else
  build_note=$(one_line < "$TMP_DIR/build_go.log")
  [ -n "$build_note" ] || build_note="compilation failed"
fi
native_run "go" "Go" "primes_1_to_100_go" "./primes_1_to_100_go" \
  "$build_status" "$build_note"

# ---------------------------------------------------------------- Blood
build_status="FAIL"
build_note=""
if [ ! -f "blood_primes/package.blood" ] || [ ! -f "blood_primes/main.blood" ]; then
  build_note="source files missing: blood_primes/package.blood or main.blood"
elif ! command -v "$BLOOD_BIN" >/dev/null 2>&1; then
  build_note="compiler not found: $BLOOD_BIN"
elif ( cd "$SCRIPT_DIR/blood_primes" && "$BLOOD_BIN" build ) \
    >"$TMP_DIR/build_blood.log" 2>&1; then
  build_status="OK"
else
  build_note=$(one_line < "$TMP_DIR/build_blood.log")
  [ -n "$build_note" ] || build_note="compilation failed"
fi
native_run "blood" "Blood" "blood_primes/blood_primes" \
  "./blood_primes/blood_primes" "$build_status" "$build_note"

# ---------------------------------------------------------------- Interpreted
script_run "python" "Python (CPython)" "$PYTHON_BIN primes_1_to_100.py" \
  "$PYTHON_BIN" "primes_1_to_100.py"
script_run "pypy" "PyPy" "$PYPY_BIN primes_1_to_100.py" \
  "$PYPY_BIN" "primes_1_to_100.py"
script_run "node" "TypeScript (Node.js)" "$NODE_BIN primes_1_to_100.ts" \
  "$NODE_BIN" "primes_1_to_100.ts"

# ---------------------------------------------------------------- Toolchain info
TOOLS="$TMP_DIR/tools.tsv"
{
  printf 'C compiler (%s)\t%s\n' "$CC_BIN" \
    "$(tool_version "$CC_BIN" --version | one_line)"
  printf 'Rust compiler (%s)\t%s\n' "$RUSTC_BIN" \
    "$(tool_version "$RUSTC_BIN" --version | one_line)"
  printf 'Go (%s)\t%s\n' "$GO_BIN" \
    "$(tool_version "$GO_BIN" version | one_line)"
  printf 'Blood (%s)\t%s\n' "$BLOOD_BIN" \
    "$(tool_version "$BLOOD_BIN" --version | one_line)"
  printf 'CPython (%s)\t%s\n' "$PYTHON_BIN" \
    "$(tool_version "$PYTHON_BIN" --version | one_line)"
  printf 'PyPy (%s)\t%s\n' "$PYPY_BIN" \
    "$(tool_version "$PYPY_BIN" --version | one_line)"
  printf 'Node.js (%s)\t%s\n' "$NODE_BIN" \
    "$(tool_version "$NODE_BIN" --version | one_line)"
  printf 'Bash shell\t%s\n' "$(printf '%s' "$BASH_VERSION" | one_line)"
} > "$TOOLS"

# ---------------------------------------------------------------- Summary values
total_rows=$(wc -l < "$RESULTS" | tr -d ' ')
pass_count=$(awk -F'\t' '$11 == "PASS" { n++ } END { print n + 0 }' "$RESULTS")
fastest=$(awk -F'\t' '
  $7 != "-" {
    v = $7 + 0
    if (!seen || v < best) { best = v; label = $1; seen = 1 }
  }
  END { if (seen) printf "%s|%.3f", label, best }
' "$RESULTS")
smallest=$(awk -F'\t' '
  $5 != "-" {
    v = $5 + 0
    if (!seen || v < best) { best = v; label = $1; seen = 1 }
  }
  END { if (seen) printf "%s|%d", label, best }
' "$RESULTS")
max_real=$(awk -F'\t' '
  $7 != "-" { v = $7 + 0; if (v > max) max = v }
  END { printf "%.3f", max }
' "$RESULTS")

if [ -n "$fastest" ]; then
  fastest_html="$(html_escape "${fastest%%|*}") &middot; ${fastest#*|} s"
else
  fastest_html="&mdash;"
fi

if [ -n "$smallest" ]; then
  smallest_html="$(html_escape "${smallest%%|*}") &middot; $(human_size "${smallest#*|}")"
else
  smallest_html="&mdash;"
fi

generated_at=$(date '+%Y-%m-%d %H:%M:%S %Z')
host_desc=$(uname -srm)

# ---------------------------------------------------------------- HTML report
HTML_TMP="$TMP_DIR/status.html"
{
  cat <<'HTML'
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Prime Numbers 1–5000 — Build &amp; Timing Status</title>
<style>
:root {
  color-scheme: light dark;
  --bg: #f5f7fb;
  --card: #ffffff;
  --fg: #1f2937;
  --muted: #64748b;
  --line: #e2e8f0;
  --accent: #2563eb;
  --ok-bg: rgba(22, 163, 74, .14);
  --ok-fg: #15803d;
  --fail-bg: rgba(220, 38, 38, .14);
  --fail-fg: #b91c1c;
  --skip-bg: rgba(100, 116, 139, .16);
  --skip-fg: #475569;
  --meter-bg: rgba(37, 99, 235, .18);
}
@media (prefers-color-scheme: dark) {
  :root {
    --bg: #0f172a;
    --card: #111827;
    --fg: #e5e7eb;
    --muted: #94a3b8;
    --line: #1f2937;
    --accent: #60a5fa;
    --ok-bg: rgba(34, 197, 94, .18);
    --ok-fg: #86efac;
    --fail-bg: rgba(248, 113, 113, .18);
    --fail-fg: #fca5a5;
    --skip-bg: rgba(148, 163, 184, .18);
    --skip-fg: #cbd5e1;
    --meter-bg: rgba(96, 165, 250, .22);
  }
}
* { box-sizing: border-box; }
body {
  margin: 0;
  background: var(--bg);
  color: var(--fg);
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.45;
}
main { max-width: 1180px; margin: 0 auto; padding: 2rem 1rem 3rem; }
h1 { margin: 0 0 .35rem; font-size: 1.55rem; }
h2 { margin: 1.8rem 0 .6rem; font-size: 1.05rem; }
.subtitle { margin: 0 0 1.25rem; color: var(--muted); font-size: .86rem; }
.cards { display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: .75rem; margin-bottom: 1.2rem; }
.card { background: var(--card); border: 1px solid var(--line); border-radius: 12px; padding: .75rem 1rem; }
.card .label { color: var(--muted); font-size: .68rem; letter-spacing: .06em; text-transform: uppercase; }
.card .value { margin-top: .2rem; font-size: 1.08rem; font-weight: 650; }
.card .detail { margin-top: .15rem; color: var(--muted); font-size: .74rem; }
.table-wrap { overflow-x: auto; background: var(--card); border: 1px solid var(--line); border-radius: 12px; }
table { width: 100%; border-collapse: collapse; font-size: .84rem; }
th, td { padding: .55rem .7rem; border-bottom: 1px solid var(--line); text-align: left; white-space: nowrap; vertical-align: top; }
th { color: var(--muted); font-size: .68rem; letter-spacing: .04em; text-transform: uppercase; background: rgba(148, 163, 184, .07); }
tbody tr:last-child td { border-bottom: 0; }
td.num { text-align: right; font-variant-numeric: tabular-nums; }
code { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: .82em; }
.badge { display: inline-block; padding: .08rem .42rem; border-radius: 999px; font-size: .68rem; font-weight: 650; }
.ok { background: var(--ok-bg); color: var(--ok-fg); }
.fail { background: var(--fail-bg); color: var(--fail-fg); }
.skip, .na { background: var(--skip-bg); color: var(--skip-fg); }
.dim { color: var(--muted); font-size: .76em; }
.meter { display: block; width: 5rem; height: 4px; margin-top: .25rem; margin-left: auto; border-radius: 99px; background: var(--meter-bg); overflow: hidden; }
.meter > span { display: block; height: 100%; border-radius: 99px; background: var(--accent); }
.notes { white-space: normal; min-width: 12rem; max-width: 24rem; color: var(--muted); font-size: .78rem; }
footer { margin-top: 1.5rem; color: var(--muted); font-size: .78rem; }
footer p { margin: .35rem 0; }
</style>
</head>
<body>
<main>
<h1>Prime Numbers 1–5000 — Build &amp; Timing Status</h1>
HTML

  printf '<p class="subtitle">Generated %s &middot; host <code>%s</code> &middot; one timed run per program using the shell <code>time</code> builtin.</p>\n' \
    "$(html_escape "$generated_at")" "$(html_escape "$host_desc")"

  printf '<section class="cards">\n'
  printf '  <div class="card"><div class="label">Programs</div><div class="value">%s</div><div class="detail">C, Rust, Go, Blood, CPython, PyPy, Node.js</div></div>\n' \
    "$total_rows"
  printf '  <div class="card"><div class="label">Output checks</div><div class="value">%s / %s</div><div class="detail">stdout matches the expected prime list</div></div>\n' \
    "$pass_count" "$total_rows"
  printf '  <div class="card"><div class="label">Fastest (real)</div><div class="value">%s</div><div class="detail">best real time in this run</div></div>\n' \
    "$fastest_html"
  printf '  <div class="card"><div class="label">Smallest executable</div><div class="value">%s</div><div class="detail">native binaries only</div></div>\n' \
    "$smallest_html"
  printf '</section>\n'

  printf '<div class="table-wrap">\n<table>\n<thead>\n<tr>'
  printf '<th>Implementation</th><th>Artifact / command</th><th>Kind</th><th>Build</th>'
  printf '<th class="num">Size</th><th class="num">Real (s)</th><th class="num">User (s)</th>'
  printf '<th class="num">Sys (s)</th><th class="num">CPU (s)</th><th>Output</th><th>Notes</th>'
  printf '</tr>\n</thead>\n<tbody>\n'

  while IFS=$'\t' read -r label artifact kind build exec_size source_size real user sys cpu output note; do
    case "$build" in
      OK) build_html='<span class="badge ok">OK</span>' ;;
      FAIL) build_html='<span class="badge fail">FAIL</span>' ;;
      N/A) build_html='<span class="badge na">N/A</span>' ;;
      *) build_html=$(printf '<span class="badge na">%s</span>' "$(html_escape "$build")") ;;
    esac

    case "$output" in
      PASS) output_html='<span class="badge ok">PASS</span>' ;;
      FAIL) output_html='<span class="badge fail">FAIL</span>' ;;
      SKIP) output_html='<span class="badge skip">SKIP</span>' ;;
      *) output_html=$(printf '<span class="badge na">%s</span>' "$(html_escape "$output")") ;;
    esac

    if [ "$exec_size" != "-" ]; then
      size_html="$(human_size "$exec_size") <span class=\"dim\">(${exec_size} B)</span>"
    elif [ "$source_size" != "-" ]; then
      size_html="— <span class=\"dim\">(script $(human_size "$source_size"))</span>"
    else
      size_html="—"
    fi

    if [ "$real" != "-" ]; then
      if [ "$max_real" != "0.000" ]; then
        width=$(awk -v v="$real" -v m="$max_real" 'BEGIN { printf "%.1f", (v / m) * 100 }')
      else
        width="0.0"
      fi
      real_html="${real}<span class=\"meter\" aria-hidden=\"true\"><span style=\"width: ${width}%\"></span></span>"
    else
      real_html="—"
    fi

    if [ "$user" = "-" ]; then user_html="—"; else user_html="$user"; fi
    if [ "$sys" = "-" ]; then sys_html="—"; else sys_html="$sys"; fi
    if [ "$cpu" = "-" ]; then cpu_html="—"; else cpu_html="$cpu"; fi
    if [ "$note" = "-" ]; then note_html=""; else note_html=$(html_escape "$note"); fi

    printf '<tr><td><strong>%s</strong></td><td><code>%s</code></td><td><span class="dim">%s</span></td><td>%s</td><td class="num">%s</td><td class="num">%s</td><td class="num">%s</td><td class="num">%s</td><td class="num">%s</td><td>%s</td><td class="notes">%s</td></tr>\n' \
      "$(html_escape "$label")" "$(html_escape "$artifact")" "$(html_escape "$kind")" \
      "$build_html" "$size_html" "$real_html" "$user_html" "$sys_html" \
      "$cpu_html" "$output_html" "$note_html"
  done < "$RESULTS"

  printf '</tbody>\n</table>\n</div>\n'

  printf '<h2>Toolchains</h2>\n<div class="table-wrap">\n<table>\n<thead><tr><th>Tool</th><th>Version</th></tr></thead>\n<tbody>\n'
  while IFS=$'\t' read -r tool_name tool_ver; do
    printf '<tr><td>%s</td><td><code>%s</code></td></tr>\n' \
      "$(html_escape "$tool_name")" "$(html_escape "$tool_ver")"
  done < "$TOOLS"
  printf '</tbody>\n</table>\n</div>\n'

  cat <<'HTML'
<footer>
<p>Timing: the shell builtin <code>time</code> reports real, user, and sys seconds for one run of each program. CPU is user + sys. Times include process startup and are not a statistically rigorous benchmark.</p>
<p>Build flags: C <code>-O2</code>; Rust <code>-O</code>; Go <code>go build -trimpath</code>; Blood <code>blood build</code>. Python, PyPy, and Node.js run from source and have no generated executable; their script size is shown for reference.</p>
<p>Generated by <code>run_all.sh</code>. Run <code>./run_all.sh --clean</code> to remove generated executables and temporary files; <code>status.html</code> is kept.</p>
</footer>
</main>
</body>
</html>
HTML
} > "$HTML_TMP"

mv "$HTML_TMP" "$HTML_FILE"

failed_count=$(awk -F'\t' '$11 != "PASS" { n++ } END { print n + 0 }' "$RESULTS")
echo "Wrote $HTML_FILE"
if [ "$failed_count" -gt 0 ]; then
  echo "warning: $failed_count program(s) did not pass; see $HTML_FILE." >&2
  exit 1
fi
exit 0
