# Prime Numbers 1–100: Python, PyPy, C, Rust, and Go

A small multi-language project that prints every prime number from 1 to 100.
It is also a compact comparison of Python implementations and compiled
languages.

The original request said “primary number”; this project interprets that as
**prime number**.

Last verified: **2026-12-03** on **macOS 27.2.1 (arm64 / Apple Silicon)**.

## Expected output

Every implementation produces the same result:

```text
Prime numbers from 1 to 100:
2 3 5 7 11 13 17 19 23 29 31 37 41 43 47 53 59 61 67 71 73 79 83 89 97
```

## Files

| File | Purpose |
|---|---|
| [`README.md`](README.md) | This document |
| [`primes_1_to_100.py`](primes_1_to_100.py) | Python source; runs on CPython and PyPy |
| [`run_with_pypy.sh`](run_with_pypy.sh) | Runs the unchanged Python source with PyPy |
| [`primes_1_to_100.c`](primes_1_to_100.c) | C17 source |
| [`primes_1_to_100.rs`](primes_1_to_100.rs) | Rust source |
| [`primes_1_to_100.go`](primes_1_to_100.go) | Go source |
| [`primes_1_to_100.spec`](primes_1_to_100.spec) | Optional PyInstaller build specification |

Build outputs use these names:

| Build output | Produced from |
|---|---|
| `primes_1_to_100` | C |
| `primes_1_to_100_rust` | Rust |
| `primes_1_to_100_go` | Go |

The native binaries are platform-specific. The versions built during this
exercise were **Mach-O 64-bit arm64** executables, so they run on macOS on
Apple Silicon. Rebuild the sources on another OS or CPU architecture.

## Languages vs. implementations

These names are not all the same kind of thing:

| Layer | Items |
|---|---|
| **Languages** | Python, C, Rust, Go |
| **Python implementations** | CPython, PyPy |
| **Meta-language / toolchain** | RPython |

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

`PYPYLOG` logs JIT traces and summaries, not generated C source. The tiny
1–100 prime program may not run long enough to trigger JIT compilation; use a
longer loop for JIT experiments.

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

### Rough performance hierarchy

For tight numeric or systems code:

```text
C ≈ Rust > Go > PyPy (after JIT warmup) > CPython
```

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
CPython. The original 1–100 prime program is too short to show a meaningful
JIT benefit.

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
```

All of these commands should print the same prime list.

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
