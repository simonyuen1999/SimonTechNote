# Prime Numbers 1–5000: Python, PyPy, C, Rust, Go, TypeScript, and Blood

A small multi-language project that prints every prime number from 1 to 5000.
It is also a compact comparison of Python implementations, compiled languages,
TypeScript running on Node.js, and Blood.

The original request said “primary number”; this project interprets that as
**prime number**.

## Experiment environment

- **Machine:** Apple Mac M1 (arm64), macOS 27.2.1 (build 26B131)
- **Experiment date and time:** 2026-12-27 10:47:18 EST (America/Toronto)
- **Timing method:** shell `time` builtin, one run per program; raw values are
  in [`status.html`](status.html)

| Toolchain | Version |
|---|---|
| C compiler | Apple clang 21.0.0 (clang-2100.4.1.1) |
| Rust | rustc 1.100.0 (0ef1bc386 2026-11-09) |
| Go | go1.27.3 darwin/arm64 |
| Blood | 0.0.25 (store vintage #e480e909) |
| CPython | 3.14.7 |
| PyPy | 8.1.1, implementing Python 3.12.15 |
| Node.js | 24.12.0 |
| TypeScript compiler (`tsc`) | 7.0.2 |
| Bash | 3.2.57(1)-release |

### Ordering observed in the experiment

- **Native executable size and speed:** **C, Blood, Rust, Go** (best/smallest
  to worst/largest). The sizes are strictly ordered; C and Blood tied at
  0.003 s real time in the saved run.
- **Interpreted implementations:** **CPython, PyPy, TypeScript** — CPython is
  fastest, PyPy is slower, and TypeScript is slowest. This ordering is by CPU
  time (`user + sys`); single-run wall-clock times can be noisier.

Recorded native executable sizes:

| Implementation | Size |
|---|---:|
| C | 33,520 B |
| Blood | 186,217 B |
| Rust | 471,800 B |
| Go | 2,413,202 B |

The experiment's generated executables and temporary files were removed with
`./run_all.sh --clean`; `status.html` is kept as the raw record.

## Expected output

Every implementation produces the same result:

```text
Prime numbers from 1 to 5000:
2 3 5 7 11 13 17 19 23 29 31 37 41 43 47 53 59 61 67 71 73 79 83 89 97 101 103 107 109 113 127 131 137 139 149 151 157 163 167 173 179 181 191 193 197 199 211 223 227 229 233 239 241 251 257 263 269 271 277 281 283 293 307 311 313 317 331 337 347 349 353 359 367 373 379 383 389 397 401 409 419 421 431 433 439 443 449 457 461 463 467 479 487 491 499 503 509 521 523 541 547 557 563 569 571 577 587 593 599 601 607 613 617 619 631 641 643 647 653 659 661 673 677 683 691 701 709 719 727 733 739 743 751 757 761 769 773 787 797 809 811 821 823 827 829 839 853 857 859 863 877 881 883 887 907 911 919 929 937 941 947 953 967 971 977 983 991 997 1009 1013 1019 1021 1031 1033 1039 1049 1051 1061 1063 1069 1087 1091 1093 1097 1103 1109 1117 1123 1129 1151 1153 1163 1171 1181 1187 1193 1201 1213 1217 1223 1229 1231 1237 1249 1259 1277 1279 1283 1289 1291 1297 1301 1303 1307 1319 1321 1327 1361 1367 1373 1381 1399 1409 1423 1427 1429 1433 1439 1447 1451 1453 1459 1471 1481 1483 1487 1489 1493 1499 1511 1523 1531 1543 1549 1553 1559 1567 1571 1579 1583 1597 1601 1607 1609 1613 1619 1621 1627 1637 1657 1663 1667 1669 1693 1697 1699 1709 1721 1723 1733 1741 1747 1753 1759 1777 1783 1787 1789 1801 1811 1823 1831 1847 1861 1867 1871 1873 1877 1879 1889 1901 1907 1913 1931 1933 1949 1951 1973 1979 1987 1993 1997 1999 2003 2011 2017 2027 2029 2039 2053 2063 2069 2081 2083 2087 2089 2099 2111 2113 2129 2131 2137 2141 2143 2153 2161 2179 2203 2207 2213 2221 2237 2239 2243 2251 2267 2269 2273 2281 2287 2293 2297 2309 2311 2333 2339 2341 2347 2351 2357 2371 2377 2381 2383 2389 2393 2399 2411 2417 2423 2437 2441 2447 2459 2467 2473 2477 2503 2521 2531 2539 2543 2549 2551 2557 2579 2591 2593 2609 2617 2621 2633 2647 2657 2659 2663 2671 2677 2683 2687 2689 2693 2699 2707 2711 2713 2719 2729 2731 2741 2749 2753 2767 2777 2789 2791 2797 2801 2803 2819 2833 2837 2843 2851 2857 2861 2879 2887 2897 2903 2909 2917 2927 2939 2953 2957 2963 2969 2971 2999 3001 3011 3019 3023 3037 3041 3049 3061 3067 3079 3083 3089 3109 3119 3121 3137 3163 3167 3169 3181 3187 3191 3203 3209 3217 3221 3229 3251 3253 3257 3259 3271 3299 3301 3307 3313 3319 3323 3329 3331 3343 3347 3359 3361 3371 3373 3389 3391 3407 3413 3433 3449 3457 3461 3463 3467 3469 3491 3499 3511 3517 3527 3529 3533 3539 3541 3547 3557 3559 3571 3581 3583 3593 3607 3613 3617 3623 3631 3637 3643 3659 3671 3673 3677 3691 3697 3701 3709 3719 3727 3733 3739 3761 3767 3769 3779 3793 3797 3803 3821 3823 3833 3847 3851 3853 3863 3877 3881 3889 3907 3911 3917 3919 3923 3929 3931 3943 3947 3967 3989 4001 4003 4007 4013 4019 4021 4027 4049 4051 4057 4073 4079 4091 4093 4099 4111 4127 4129 4133 4139 4153 4157 4159 4177 4201 4211 4217 4219 4229 4231 4241 4243 4253 4259 4261 4271 4273 4283 4289 4297 4327 4337 4339 4349 4357 4363 4373 4391 4397 4409 4421 4423 4441 4447 4451 4457 4463 4481 4483 4493 4507 4513 4517 4519 4523 4547 4549 4561 4567 4583 4591 4597 4603 4621 4637 4639 4643 4649 4651 4657 4663 4673 4679 4691 4703 4721 4723 4729 4733 4751 4759 4783 4787 4789 4793 4799 4801 4813 4817 4831 4861 4871 4877 4889 4903 4909 4919 4931 4933 4937 4943 4951 4957 4967 4969 4973 4987 4993 4999
```

The source and executable names keep the historical `1_to_100` suffix; the
programs now compute primes from 1 to 5000 (669 primes).

## Files

| File | Purpose |
|---|---|
| [`README.md`](README.md) | This document |
| [`primes_1_to_100.py`](primes_1_to_100.py) | Python source; runs on CPython and PyPy |
| [`run_with_pypy.sh`](run_with_pypy.sh) | Runs the unchanged Python source with PyPy |
| [`primes_1_to_100.c`](primes_1_to_100.c) | C17 source |
| [`primes_1_to_100.rs`](primes_1_to_100.rs) | Rust source |
| [`primes_1_to_100.go`](primes_1_to_100.go) | Go source |
| [`primes_1_to_100.ts`](primes_1_to_100.ts) | TypeScript source; executed by Node.js |
| [`blood_primes/main.blood`](blood_primes/main.blood) | Blood source |
| [`blood_primes/package.blood`](blood_primes/package.blood) | Blood package manifest |
| [`run_all.sh`](run_all.sh) | Builds, times, and reports all implementations in `status.html` |
| [`status.html`](status.html) | Generated build-size and timing status report |
| [`primes_1_to_100.spec`](primes_1_to_100.spec) | Optional PyInstaller build specification |

Build outputs use these names:

| Build output | Produced from |
|---|---|
| `primes_1_to_100` | C |
| `primes_1_to_100_rust` | Rust |
| `primes_1_to_100_go` | Go |
| `blood_primes/blood_primes` | Blood |

The native binaries are platform-specific. The versions built during this
exercise were **Mach-O 64-bit arm64** executables, so they run on macOS on
Apple Silicon. Rebuild the sources on another OS or CPU architecture.

## Languages vs. implementations

These names are not all the same kind of thing:

| Layer | Items |
|---|---|
| **Languages** | Python, C, Rust, Go, TypeScript, Blood |
| **Python implementations** | CPython, PyPy |
| **Meta-language / toolchain** | RPython |
| **JavaScript runtime** | Node.js (V8) |

- **Python** is the language.
- **CPython** is the reference implementation, written mainly in C.
- **PyPy** is an alternative Python implementation written in RPython.
- **RPython** is a restricted subset of Python plus a translation toolchain
  used to build PyPy.
- **C**, **Rust**, and **Go** are separate languages with their own compilers
  and runtimes.

## Quick start

From this directory:

```bash
# CPython
python3 primes_1_to_100.py

# PyPy
pypy3 primes_1_to_100.py

# PyPy via the wrapper
./run_with_pypy.sh

# C
clang -std=c17 -Wall -Wextra -Wpedantic -O2 \
  primes_1_to_100.c -o primes_1_to_100
./primes_1_to_100

# Rust
rustc --edition 2021 -O \
  primes_1_to_100.rs -o primes_1_to_100_rust
./primes_1_to_100_rust

# Go
go build -trimpath -o primes_1_to_100_go primes_1_to_100.go
./primes_1_to_100_go

# TypeScript (Node.js 24 runs .ts directly)
node primes_1_to_100.ts

# Blood
(cd blood_primes && blood test)
(cd blood_primes && blood run)

# Build, time, and report every implementation in status.html
./run_all.sh

# Remove generated executables and temporary files
./run_all.sh --clean
```

## Toolchain installation on macOS

The versions below were present on the verification machine. Newer versions
are generally fine, but record the versions you use.

| Tool | Verified version | Installation |
|---|---|---|
| Xcode Command Line Tools | Apple clang 21.0.0, GNU Make 3.81 | `xcode-select --install` |
| Homebrew | 7.0.13 | See below |
| CPython | 3.14.7 | `brew install python` |
| Tk for CPython | Tk 9.0 | `brew install python-tk@3.14` |
| PyPy | 8.1.1, implementing Python 3.12.15 | `brew install pypy3` |
| Rust | 1.100.0 | `rustup` (recommended) or `brew install rust` |
| Go | 1.27.3 | `brew install go` |
| Node.js | 24.12.0 | `nvm` (recommended) or `brew install node` |
| TypeScript compiler (`tsc`) | 7.0.2 | `npm install -g typescript` |
| Blood | 0.0.25 | Installer from the Blood project (see [Blood](#blood)) |

### Xcode Command Line Tools

The C compiler, linker, `make`, and headers come from the Xcode Command Line
Tools:

```bash
xcode-select --install
```

Verify:

```bash
xcode-select -p
clang --version
make --version
```

On this machine:

```text
/Library/Developer/CommandLineTools
Apple clang version 21.0.0
GNU Make 3.81
```

`/usr/bin/gcc` on macOS is an Apple Clang compatibility shim, not GNU GCC.

### Homebrew

If Homebrew is missing:

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
```

Verify:

```bash
brew --version
```

### CPython and Tkinter

```bash
brew install python
brew install python-tk@3.14
```

Replace `3.14` with the minor version of your `python3` if different.

Verify:

```bash
python3 --version
python3 -c "import tkinter; print(tkinter.TkVersion)"
```

On the verification machine this reported Python 3.14.7 and Tk 9.0.

### PyPy

```bash
brew install pypy3
```

This installs the `pypy3` and `pypy3.12` commands. Verify:

```bash
pypy3 --version
pypy3 --info
```

The verified installation reported:

```text
Python 3.12.15
[PyPy 8.1.1 with GCC Apple LLVM 21.0.0]
```

`brew install pypy3` installs a **prebuilt bottle**, not a compiler toolchain.
It does not install Clang or `make`. Its declared dependencies are `gdbm`,
`openssl@3`, `sqlite`, and `xz`, with `ca-certificates` and `readline` pulled in
transitively. The Clang/Make toolchain on this machine came from the Xcode
Command Line Tools.

`pypy3 --info` includes build metadata such as:

```text
[translation]
    backend = 'c'
    cc = 'clang'
```

That describes how the prebuilt PyPy binary was compiled. It does **not** mean
PyPy compiles your script to C when you run it.

> **Important:** Homebrew’s PyPy formula does **not** include Tkinter. See
> [Tkinter and PyPy](#tkinter-and-pypy) below.

### Rust

The recommended installation is `rustup`:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

Verify:

```bash
rustc --version
cargo --version
```

Alternatively:

```bash
brew install rust
```

Rust uses the system linker, so the Xcode Command Line Tools are still needed
on macOS.

### Go

```bash
brew install go
```

Verify:

```bash
go version
```

### Optional: PyInstaller

Use a virtual environment to avoid modifying the Homebrew Python installation:

```bash
python3 -m venv .venv
source .venv/bin/activate
python -m pip install --upgrade pip pyinstaller
```

## Python: CPython and PyPy

### Source

The Python program is [`primes_1_to_100.py`](primes_1_to_100.py). It uses a
simple trial-division `is_prime` function and prints the results on one line.

### Run with CPython

```bash
python3 primes_1_to_100.py
```

`python3` is CPython on this machine. CPython is the reference implementation,
has the strongest C-extension and packaging compatibility, and is the default
choice for most Python work.

### Run with PyPy

The same source runs without modification:

```bash
pypy3 primes_1_to_100.py
```

Or use the wrapper:

```bash
./run_with_pypy.sh
```

The wrapper checks that `pypy3` exists and then executes the unchanged Python
file. It supports an alternative interpreter path through `PYPY_BIN`:

```bash
PYPY_BIN=/path/to/pypy3 ./run_with_pypy.sh
```

PyPy implements Python 3.12 in this installation. Programs using only standard
Python syntax generally run unchanged. PyPy can lag the newest CPython version,
and some CPython-specific C extensions may be unavailable or slower.

## RPython

**PyPy is implemented in RPython, not CPython.**

RPython is a restricted subset of Python plus a translation framework. When
PyPy itself is built, the RPython toolchain:

1. Translates the PyPy interpreter to C.
2. Generates the garbage collector used by the translated program.
3. Can generate tracing-JIT support.
4. Compiles the generated C with a C compiler such as Clang.

That produces the `pypy3` executable.

Important consequences:

- Running `pypy3 my_script.py` does **not** invoke RPython or generate C.
- There are no per-run C intermediate files to keep or clean up.
- RPython is not a general Python-to-C compiler.
- RPython cannot generally compile an arbitrary Python program, especially a
  dynamic Tkinter GUI, into a standalone native executable.
- To run PyPy, you do **not** install RPython separately.

Building PyPy from source is a larger operation and requires:

- Xcode Command Line Tools (Clang and `make`)
- CPython 3 as a build bootstrap
- The PyPy source repository, which contains RPython
- Native dependencies such as OpenSSL, SQLite, and libffi
- The `rpython` translator from the PyPy source tree

For build instructions, see the
[PyPy documentation](https://doc.pypy.org/en/latest/build.html).

### Inspecting PyPy JIT activity

Running `pypy3 script.py` does not produce C intermediate files. The JIT
compiles hot traces to machine code in memory. There is no `--keep-temps`
flag equivalent to a C compiler’s `-save-temps`.

Useful inspection commands:

```bash
# Show how this PyPy binary was built
pypy3 --info

# List advanced JIT options
pypy3 --jit help

# Disable the JIT
pypy3 --jit off primes_1_to_100.py

# Lower the tracing threshold (useful for experiments)
pypy3 --jit threshold=10 primes_1_to_100.py

# Keep a JIT summary log
PYPYLOG=jit-summary:/tmp/pypy-jit.log pypy3 primes_1_to_100.py

# Keep optimized JIT trace logs (can be large)
PYPYLOG=jit-log-opt:/tmp/pypy-jit.log pypy3 primes_1_to_100.py
```

`PYPYLOG` logs JIT traces and summaries, not generated C source. The
1–5000 prime program may still not run long enough to trigger JIT compilation;
use a longer loop for JIT experiments.

## Tkinter and PyPy

CPython on this machine can import Tkinter:

```text
$ python3 -c "import tkinter; print(tkinter.TkVersion)"
9.0
```

The Homebrew PyPy installation cannot:

```text
$ pypy3 -c "import tkinter"
ModuleNotFoundError: No module named '_tkinter.tklib_cffi'
```

The Homebrew formula states:

> “tkinter is not provided as it needs end-of-life Tcl/Tk 8.6”

See the [Homebrew pypy3.12 formula](https://formulae.brew.sh/formula/pypy3.12).

Tkinter is part of the standard library, not a package that can be installed
with `pip`. A PyPy build must include a compatible `_tkinter` implementation.
`python-tk@3.14` is for CPython and does not add Tkinter to PyPy.

Practical options for a Tkinter GUI:

| Option | Description |
|---|---|
| **CPython GUI** | Recommended if the GUI already works under CPython |
| **CPython GUI + PyPy worker** | Keep Tkinter in CPython and run CPU-heavy work in a PyPy subprocess |
| **Tk-enabled PyPy build** | Build or obtain PyPy with Tcl/Tk 8.6 support; more involved |
| **Rewrite the GUI toolkit** | Only if you specifically need a toolkit with better PyPy support |

A GUI is usually event-driven and spends its time in Tcl/Tk, so PyPy’s JIT is
unlikely to make the GUI noticeably faster. PyPy may also use more memory.

## C

Source: [`primes_1_to_100.c`](primes_1_to_100.c)

### Build

```bash
clang -std=c17 -Wall -Wextra -Wpedantic -O2 \
  primes_1_to_100.c -o primes_1_to_100
```

Or with GCC/Linux:

```bash
gcc -std=c17 -Wall -Wextra -Wpedantic -O2 \
  primes_1_to_100.c -o primes_1_to_100
```

Or with the generic `cc` driver:

```bash
cc -std=c17 -O2 primes_1_to_100.c -o primes_1_to_100
```

### Run

```bash
./primes_1_to_100
```

C provides direct control, a stable ABI, and predictable native performance.
The tradeoff is manual memory management, undefined behavior, and weaker
safety guarantees.

## Rust

Source: [`primes_1_to_100.rs`](primes_1_to_100.rs)

### Build

```bash
rustc --edition 2021 -O \
  primes_1_to_100.rs -o primes_1_to_100_rust
```

The `-O` flag enables optimization. For a larger project, use Cargo:

```bash
cargo new primes_rs
# put the code in primes_rs/src/main.rs
cd primes_rs
cargo build --release
./target/release/primes_rs
```

### Run

```bash
./primes_1_to_100_rust
```

Rust provides C-like performance with compile-time memory safety and
data-race safety in safe code. The costs are a steeper learning curve and
often longer compile times.

## Go

Source: [`primes_1_to_100.go`](primes_1_to_100.go)

### Build

```bash
go build -trimpath -o primes_1_to_100_go primes_1_to_100.go
```

### Run

```bash
./primes_1_to_100_go
```

Or run without creating a binary:

```bash
go run primes_1_to_100.go
```

Go emphasizes simplicity, fast builds, goroutines, channels, and a strong
standard library. It is a good fit for network services and command-line
tools. Garbage collection makes it less suitable for hard real-time or
extremely memory-constrained work.

### Cross-compilation

Go can cross-compile to another OS/architecture:

```bash
GOOS=linux GOARCH=amd64 \
  go build -trimpath -o primes_1_to_100_linux primes_1_to_100.go
```

## TypeScript

Source: [`primes_1_to_100.ts`](primes_1_to_100.ts)

TypeScript is a statically typed superset of JavaScript. Node.js provides the
runtime; the TypeScript compiler (`tsc`) checks types. Recent Node.js versions
can also execute type-annotated `.ts` files directly by stripping the type
annotations.

### Run

Node.js 24 runs the source directly, with no separate compile step:

```bash
node primes_1_to_100.ts
```

The source uses only erasable type syntax, so Node.js creates no build output.

### Type-check

```bash
tsc --noEmit --strict --target es2022 primes_1_to_100.ts
```

This checks the program's types without emitting JavaScript.

### Compile and run the JavaScript

For runtimes that do not execute `.ts` files directly, compile first:

```bash
tsc --target es2022 --outDir /tmp/tsbuild primes_1_to_100.ts
node /tmp/tsbuild/primes_1_to_100.js
```

### Notes

- Type annotations are removed at compile time or by Node.js type stripping;
  they do not change runtime behavior.
- Node.js uses V8 with a garbage collector, so performance is JavaScript-class,
  not native machine-code speed.
- For older Node.js versions, use the compile-and-run path above or a loader
  such as `tsx`.
- Pin or document the Node.js version: `.ts` execution support and type
  stripping behavior differ between releases.

## Blood

Source: [`blood_primes/main.blood`](blood_primes/main.blood)
Manifest: [`blood_primes/package.blood`](blood_primes/package.blood)

Blood is a statically typed, systems-oriented language with ownership and
borrowing, explicit `needs` effect rows and `fails` error rows, and
ahead-of-time native compilation. It is pre-alpha (0.0.25 verified here), so
syntax, standard library APIs, and toolchains may change between releases.

The Blood implementation lives in a package directory, so it differs from the
single-file C, Go, Rust, Python, and TypeScript programs:

```text
blood_primes/
├── package.blood   # package name and entry point
└── main.blood      # is_prime, primes_up_to, main, and tests
```

### Install

Blood 0.0.25 was verified on macOS arm64 with Apple Clang 21.0.0. It requires
Clang 16+ (`$BLOOD_CC` selects a compiler). The installer puts `blood` and its
standard-library store together under `~/.blood`:

```bash
curl -fsSL https://raw.githubusercontent.com/anomalyco/blood/HEAD/tools/install/install.sh -o install.sh
sh install.sh
export PATH="$HOME/.blood/bin:$PATH"
blood --version
```

### Check, lint, and test

From this directory:

```bash
cd blood_primes
blood check
blood lint
blood test
```

### Run

```bash
blood run
```

### Build and run the native binary

```bash
blood build
./blood_primes
```

`blood build` produces the `blood_primes` executable inside the package
directory; the package's `.gitignore` excludes it.

## Build, timing, and status report (`run_all.sh`)

[`run_all.sh`](run_all.sh) automates the whole comparison from this directory:

```bash
./run_all.sh
```

It builds the compiled programs, runs every implementation under the shell
`time` builtin, and writes [`status.html`](status.html). The report records:

- build status for each compiled program,
- native executable size (interpreted programs show their script size instead),
- `real`, `user`, and `sys` seconds from `time`, plus `CPU = user + sys`,
- whether stdout matches the expected prime list,
- toolchain versions, host, and generation time.

Commands used by the script:

| Implementation | Build / run command |
|---|---|
| C | `cc -std=c17 -Wall -Wextra -Wpedantic -O2 ...` |
| Rust | `rustc --edition 2021 -O ...` |
| Go | `go build -trimpath ...` |
| Blood | `blood build` in `blood_primes/` |
| CPython | `python3 primes_1_to_100.py` |
| PyPy | `pypy3 primes_1_to_100.py` |
| TypeScript | `node primes_1_to_100.ts` |

The generated executables use these names:

| Executable | Built from |
|---|---|
| `primes_1_to_100` | C |
| `primes_1_to_100_rust` | Rust |
| `primes_1_to_100_go` | Go |
| `blood_primes/blood_primes` | Blood |

Each program is timed once; the `time` values include process startup and
are not a rigorous benchmark. The script exits non-zero if any program fails
to build or does not produce the expected output, but it still writes the
report. Command paths can be overridden through the environment variables
`CC`, `RUSTC`, `GO`, `BLOOD_BIN`, `PYTHON`, `PYPY`, and `NODE`.

### Clean

```bash
./run_all.sh --clean
```

This removes the generated C, Rust, Go, and Blood executables, the Blood
package's `.blood` build directory, Python cache directories, and the
temporary timing files; they can all be regenerated by running the script
again. `status.html` is kept.

## Comparison

| Name | What it is | Memory management | Execution / performance | Concurrency | Typical use |
|---|---|---|---|---|---|
| **Python** | Dynamic language | Automatic, via implementation | Interpreted/JIT depending on implementation; slower baseline, fast with native libraries | GIL in CPython/PyPy; `asyncio`, threads, multiprocessing | Scripting, data/ML, web, automation |
| **CPython** | Reference Python implementation in C | Reference counting + cycle GC | Bytecode interpreter with adaptive specialization; C extensions close gaps | GIL by default; free-threaded builds emerging | Default Python, compatibility, embedding |
| **PyPy** | Alternative Python implementation built with RPython | Tracing GC | Meta-tracing JIT; strong on long-running pure-Python CPU work | GIL; similar threading limits | CPU-bound pure-Python services, research |
| **RPython** | Restricted Python subset + translation toolchain | GC generated by toolchain | Ahead-of-time translation to C; near-C VM code | Depends on target | Building interpreters/VMs such as PyPy |
| **C** | Minimal systems language | Manual (`malloc`/`free`) | Compiled native code; fastest and most predictable | C11 threads/atomics, pthreads; manual | OS, embedded, libraries, FFI |
| **Rust** | Systems language with ownership | Ownership/borrowing, no GC | LLVM native code; broadly C-level performance | Native threads, async, compile-time `Send`/`Sync` | Systems, CLI, WebAssembly, services |
| **Go** | Statically typed, GC’d language | Garbage collected | Compiled native code; fast builds | Goroutines and channels | Cloud services, APIs, DevOps |
| **TypeScript** | Typed superset of JavaScript; compiles to JavaScript | Garbage collected by the JS runtime | JIT-compiled JavaScript (V8 in Node.js) | Event loop, `async`/`await`, worker threads | Web, Node.js services, tooling, typed application code |
| **Blood** | Statically typed systems language (pre-alpha); explicit `needs`/`fails` rows | Ownership and borrowing; zero-RC buffers | Ahead-of-time compiled native code via Clang | Threads, channels, and tasks in `std` | Systems and application programming; experimental |

### Rough performance hierarchy

For tight numeric or systems code:

```text
C ≈ Rust > Go > PyPy (after JIT warmup) > CPython
```

For this specific 1–5000 prime experiment on the Mac M1, the observed native
ordering was **C, Blood, Rust, Go**, and among interpreted runs **CPython**
was faster than **PyPy**, with **TypeScript** slowest; see
[Experiment environment](#experiment-environment).

This is workload-dependent:

- CPython with NumPy can be fast because the heavy work runs in native code.
- PyPy can beat CPython by large factors on pure-Python loops.
- Go is usually within a small multiple of C for service workloads.
- RPython-generated VM code is near-C, but RPython is not a general
  application language.

### Safety comparison

- **Rust:** strongest mainstream story; safe code prevents memory errors and
  data races at compile time.
- **Go:** memory-safe, but data races and nil-pointer panics are possible.
- **Python/CPython/PyPy:** memory-safe, but dynamic type errors appear at
  runtime.
- **C:** no memory safety; buffer overflows and undefined behavior are
  possible.
- **RPython:** translation-time checks, but it is a niche language-implementation
  tool, not a general safety-first application language.

## PyPy JIT performance benchmark

A small pure-Python CPU-bound loop was measured on this machine:

```python
import time

def work(n: int) -> int:
    total = 0
    for i in range(n):
        total += (i * i) % 7
    return total

# Warm up so PyPy has a chance to JIT-compile the hot loop.
work(200_000)

start = time.perf_counter()
result = work(10_000_000)
elapsed = time.perf_counter() - start
print(f"result={result} elapsed={elapsed:.6f}s")
```

Results:

| Run | CPython 3.14.7 | PyPy 8.1.1 |
|---|---:|---:|
| 1 | 0.500203 s | 0.012529 s |
| 2 | 0.496107 s | 0.012174 s |
| 3 | 0.512588 s | 0.012627 s |
| Median | ~0.500 s | ~0.0125 s |

This is roughly a **40× speedup** for this particular microbenchmark.

Caveats:

- This is a best-case, JIT-friendly microbenchmark, not a general benchmark.
- Short scripts see little or no benefit because JIT warmup dominates.
- I/O-bound programs see little benefit.
- C-extension-heavy programs may be faster on CPython.
- PyPy may use more memory.
- PyPy still has a GIL, so CPU-bound multithreading does not scale across
  cores.
- CPython 3.11+ has a specializing adaptive interpreter, and newer versions
  include experimental JIT work, narrowing the gap in some cases.

PyPy startup on this machine was approximately 24 ms median, similar to
CPython. The 1–5000 prime program is still short enough that startup and JIT
warmup dominate, so it does not show a meaningful JIT benefit.

## Packaging Python programs as executables

A PyInstaller-style “executable” does not usually compile Python to native
machine code. It bundles:

- your compiled Python bytecode,
- an embedded Python interpreter,
- third-party dependencies,
- a native bootloader.

The target machine does not need Python installed, but Python still runs
inside the package.

### CPython + PyInstaller (recommended for Tkinter GUIs)

From this directory:

```bash
python3 -m venv .venv
source .venv/bin/activate
python -m pip install --upgrade pip pyinstaller

# Console program
pyinstaller --onefile primes_1_to_100.py

# Tkinter GUI
pyinstaller --onefile --windowed your_gui.py
```

A PyInstaller spec file is already present:
[`primes_1_to_100.spec`](primes_1_to_100.spec). If PyInstaller is installed,
it can be used with:

```bash
pyinstaller primes_1_to_100.spec
```

PyInstaller outputs are specific to the OS and CPU architecture used to build
them.

### PyPy packaging

PyPy has no built-in `--onefile` / `--standalone` command for arbitrary Python
programs.

- PyInstaller is built around CPython internals and does not reliably support
  PyPy, especially with C extensions.
- RPython can produce native executables only for restricted RPython programs,
  not arbitrary Python/Tkinter applications.
- The practical PyPy approach is to distribute the PyPy runtime directory
  together with the application.

A bundled layout might look like:

```text
MyApp/
├── pypy3-runtime/
│   ├── bin/pypy3
│   ├── lib-python/
│   ├── lib_pypy/
│   ├── site-packages/
│   └── ...
├── app/
│   └── my_gui.py
└── launch.sh
```

The runtime must match the target OS and CPU architecture, and the Tkinter
problem remains: the bundled PyPy must include Tk support.

### Native C, Rust, and Go

C, Rust, and Go produce native executables directly. They do not need Python,
PyPy, or a separately installed language runtime on the target machine, but
the binary is specific to the target OS and architecture.

## Reproducing all results

From this directory:

```bash
python3 primes_1_to_100.py
pypy3 primes_1_to_100.py
./run_with_pypy.sh

clang -std=c17 -Wall -Wextra -Wpedantic -O2 \
  primes_1_to_100.c -o primes_1_to_100
./primes_1_to_100

rustc --edition 2021 -O \
  primes_1_to_100.rs -o primes_1_to_100_rust
./primes_1_to_100_rust

go build -trimpath -o primes_1_to_100_go primes_1_to_100.go
./primes_1_to_100_go

node primes_1_to_100.ts

(cd blood_primes && blood test)
(cd blood_primes && blood run)
```

All of these commands should print the same prime list.

To run the same checks through one script and regenerate the size/timing
report:

```bash
./run_all.sh
```

## Troubleshooting

### `pypy3: command not found`

```bash
brew install pypy3
```

Ensure `/opt/homebrew/bin` is in `PATH`.

### `ModuleNotFoundError: No module named '_tkinter.tklib_cffi'`

The installed PyPy lacks Tkinter. Use CPython for the GUI, build/obtain a
Tk-enabled PyPy, or split the GUI and compute worker into separate processes.

Do not try to fix this with `pip install tkinter`; Tkinter is part of the
standard library and requires a native Tcl/Tk binding.

### `clang: error` or missing headers

```bash
xcode-select --install
```

### Rust linker errors

Install the Xcode Command Line Tools:

```bash
xcode-select --install
```

### `go: command not found`

```bash
brew install go
```

### `externally-managed-environment` from `pip`

Use a virtual environment:

```bash
python3 -m venv .venv
source .venv/bin/activate
python -m pip install pyinstaller
```

### Wrong CPU architecture

Rebuild on the target architecture. A macOS arm64 binary will not run on an
Intel Mac, and a Linux binary will not run on macOS. Go can cross-compile with
`GOOS`/`GOARCH`; C and Rust need an appropriate cross toolchain.

### macOS Gatekeeper

Distributed `.app` bundles and signed executables should be code-signed and,
for external distribution, notarized. Do not disable Gatekeeper globally as a
workaround.

## Selection guide

| Need | Recommended choice |
|---|---|
| Data science, ML, scripting, automation, glue code | Python + CPython |
| Long-running pure-Python CPU-bound service with acceptable compatibility gaps | PyPy |
| Build a language interpreter or VM with generated GC/JIT support | RPython |
| OS, embedded, stable C ABI, maximum control | C |
| Systems programming with C-like speed and memory safety | Rust |
| Cloud services, APIs, network daemons, CLIs, fast builds | Go |
| Hard real-time or extremely latency-sensitive work | C or Rust |
| Tkinter GUI on a machine without Python installed | CPython + PyInstaller (or another native GUI stack) |

## References

- [Python documentation](https://docs.python.org/3/)
- [PyPy downloads](https://pypy.org/download.html)
- [PyPy build documentation](https://doc.pypy.org/en/latest/build.html)
- [Homebrew pypy3.12 formula](https://formulae.brew.sh/formula/pypy3.12)
- [PyInstaller documentation](https://pyinstaller.org/en/stable/)
- [Rust installation](https://www.rust-lang.org/tools/install)
- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Go documentation](https://go.dev/doc/)
- [Go downloads](https://go.dev/dl/)
- [C17 standard overview](https://en.wikipedia.org/wiki/C17_(C_standard_revision))
- [Blood repository](https://github.com/anomalyco/blood)

## Appendix: What is PyPy, and how does it relate to CPython?

**CPython** and **PyPy** are two implementations of the Python language, not
two languages and not two names for the same runtime.

- **Python** is the language: its syntax and behavior.
- **CPython** is the reference implementation. It is written mainly in C,
  executes Python bytecode, and is what you get when you type `python3` on
  most systems. Recent CPython versions use an adaptive specializing
  interpreter and include experimental JIT work.
- **PyPy** is an alternative implementation. It is built with **RPython**
  (a restricted subset of Python), and the RPython toolchain translates that
  code to C. PyPy includes a meta-tracing JIT and a tracing garbage collector.

### CPython vs. PyPy at a glance

| | CPython | PyPy |
|---|---|---|
| Role | Reference implementation | Alternative implementation |
| Implemented in | C | RPython, translated to C |
| How code runs | Bytecode interpreter with adaptive specialization | Interpreter plus meta-tracing JIT |
| Typical startup | Fast | Slower; the JIT needs warmup |
| Long-running pure-Python loops | Baseline | Often much faster after warmup |
| C extensions | Best compatibility | Partial compatibility |
| Version on the experiment machine | 3.14.7 | 8.1.1, implementing Python 3.12.15 |
| Tkinter on that machine | Available | Missing in Homebrew PyPy |
| Typical use | Default for most Python work | Long-running CPU-bound pure-Python workloads |

### Relationship and common misconceptions

- **Same language, different runtime:** the same `primes_1_to_100.py` runs
  under both `python3` and `pypy3` without modification.
- PyPy does not need CPython installed to run a Python 3 script, and it is not
  a separate language.
- PyPy is not a CPython plugin or a fork; it is an independent implementation.
- Running `pypy3 script.py` does **not** compile the script to C. The RPython
  toolchain was used to build PyPy itself; your script is still interpreted
  and JIT-compiled at runtime.
- PyPy may lag behind CPython's newest language features, and C-extension
  compatibility varies.
- In the tiny 1–5000 prime experiment, CPython was faster than PyPy because
  PyPy's startup and JIT-warmup cost outweighed the small calculation. The
  PyPy JIT benchmark earlier in this README shows the opposite for a longer
  CPU-bound loop.

### Commands

```bash
python3 primes_1_to_100.py   # CPython
pypy3 primes_1_to_100.py     # PyPy
```

For installation details, Tkinter notes, RPython details, and the JIT
benchmark, see the sections earlier in this README.
