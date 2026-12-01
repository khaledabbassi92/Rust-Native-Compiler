# Zuno

Zuno is a native programming language compiler implemented in Rust. It uses Rust for compiler development and NASM x86-64 assembly for native code generation.

## Requirements

The following tools are required to build Zuno applications on Windows x86-64:

- **Rust** – Compiler development and building Zuno from source.
- **Cargo** – Rust package manager and build system.
- **NASM** – Assembles generated x86-64 assembly.
- **LLVM (LLD)** – Provides `lld-link` for linking native executables.
- **Visual Studio Build Tools / Windows SDK** – Provides Windows development libraries required by the runtime.

## Installation

### 1. Install Rust and Cargo

Download and install Rust using [rustup](https://rustup.rs/).

Verify installation:

```powershell
rustc --version
cargo --version
```

### 2. Install NASM

Download NASM from [nasm.us](https://www.nasm.us/).

Verify installation:

```powershell
nasm -v
```

### 3. Install LLVM

Download LLVM from [LLVM Releases](https://github.com/llvm/llvm-project/releases).

Ensure `lld-link` is available in your system PATH.

Verify installation:

```powershell
lld-link --version
```

### 4. Install Windows SDK

Install Visual Studio Build Tools with the Windows SDK component.

This provides the Windows libraries required for native linking.

## Build Zuno

Clone the repository and navigate to its directory:

```powershell
git clone [<repository-url>](https://github.com/khaledabbassi92/Rust-Native-Compiler)
cd Rust-Native-Compiler
```

Build the compiler:

```powershell
cargo build --release
```

The executable will be generated at:

```text
target/release/zuno.exe
```

## Running Zuno Applications

```powershell
# Build a native executable
target\release\zuno.exe build examples/hello.zuno

# Build and run a program
target\release\zuno.exe run examples/hello.zuno

# Check source code
target\release\zuno.exe check examples/hello.zuno

# Inspect AST
target\release\zuno.exe inspect examples/hello.zuno --stage ast

# Inspect IR
target\release\zuno.exe inspect examples/hello.zuno --stage ir

# Display version
target\release\zuno.exe --version
```
