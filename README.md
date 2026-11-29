# Zuno

Zuno is a native programming language compiler implemented in Rust. Rust is used to develop the compiler; users of the language will run the prebuilt `zuno` executable and do not need Rust or Cargo installed.

## CLI

```powershell
target\release\zuno.exe build examples/hello.zuno
target\release\zuno.exe run examples/hello.zuno
target\release\zuno.exe check examples/hello.zuno
target\release\zuno.exe inspect examples/hello.zuno --stage ast
target\release\zuno.exe inspect examples/hello.zuno --stage ir
target\release\zuno.exe --version
```

`inspect` currently supports `ast` and `ir`. `build` emits NASM x86-64 assembly and, on Windows, assembles and links it into `build/<source-name>.exe` when NASM and a supported linker are available. The current runtime backend targets Windows x86-64.

## Build the compiler from source

Compiler contributors need Rust 1.85+ (edition 2024):

```powershell
cargo build --release
```

The resulting CLI binary is `target/release/zuno.exe`. End users do not need the Rust toolchain; releases will distribute the compiled executable and required native toolchain components.
