
mod core;
mod emitter;
mod ir;
mod lexer;
mod parser;
mod runtime;

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

use emitter::Emitter;
use ir::{IRGenerator, IRProgram};
use lexer::Lexer;
use parser::Parser;
use runtime::WindowsRuntimeEmitter;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn help() {
    println!(
        r#"
ZUNO — Native Programming Language

USAGE:
    zuno <command> <file.zuno>

COMMANDS:
    build <file>                 Compile to native executable
    run <file>                   Compile and execute
    check <file>                 Check source without building
    inspect <file> --stage ast   Inspect abstract syntax tree
    inspect <file> --stage ir    Inspect intermediate representation
    clean                        Remove generated build files
    help                         Show this help
    --version                    Show version

EXAMPLES:
    zuno build examples/hello.zuno
    zuno run examples/hello.zuno
    zuno check examples/hello.zuno
    zuno inspect examples/hello.zuno --stage ast
    zuno inspect examples/hello.zuno --stage ir
"#
    );
}

fn read_source(path: &Path) -> Result<String, String> {
    if path.extension().and_then(|ext| ext.to_str()) != Some("zuno") {
        return Err(format!(
            "expected a .zuno source file, got '{}'",
            path.display()
        ));
    }

    if !path.is_file() {
        return Err(format!("file not found: {}", path.display()));
    }

    fs::read_to_string(path)
        .map_err(|error| format!("cannot read '{}': {error}", path.display()))
}

fn compile_to_ir(source: &str) -> Result<(Vec<core::ASTNode>, IRProgram), String> {
    let tokens = Lexer::new(source).tokenize();
    let ast = Parser::new(tokens).parse_program();

    let ir = IRGenerator::new().generate_program(ast.clone());

    Ok((ast, ir))
}

fn output_paths(source_path: &Path) -> Result<(PathBuf, PathBuf), String> {
    let stem = source_path
        .file_stem()
        .and_then(|name| name.to_str())
        .ok_or("invalid source filename")?;

    let build_dir = PathBuf::from("build");

    fs::create_dir_all(&build_dir)
        .map_err(|error| format!("cannot create build directory: {error}"))?;

    Ok((
        build_dir.join(format!("{stem}.asm")),
        build_dir.join(format!("{stem}.exe")),
    ))
}

fn emit_assembly(ir: &IRProgram, asm_path: &Path) -> Result<(), String> {
    let runtime = WindowsRuntimeEmitter::new();
    let emitter = Emitter::new(&runtime);

    emitter
        .emit_bundled_to_file(ir, &asm_path.to_string_lossy())
        .map_err(|error| format!("assembly generation failed: {error}"))
}

fn tool_exists(name: &str) -> bool {
    #[cfg(windows)]
    let command = "where.exe";

    #[cfg(not(windows))]
    let command = "which";

    Command::new(command)
        .arg(name)
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

fn native_build(asm: &Path, exe: &Path) -> Result<(), String> {
    if !cfg!(windows) {
        return Err(
            "native executable generation currently supports Windows x64 only".into(),
        );
    }

    if !tool_exists("nasm") {
        return Err(format!(
            "NASM is missing from PATH. Assembly generated at '{}'.",
            asm.display()
        ));
    }

    let linker = if tool_exists("lld-link") {
        "lld-link"
    } else if tool_exists("link") {
        "link"
    } else {
        return Err(
            "No linker found. Install LLVM lld-link or Visual Studio C++ Build Tools."
                .into(),
        );
    };

    let obj = exe.with_extension("obj");

    let assembled = Command::new("nasm")
        .arg("-f")
        .arg("win64")
        .arg(asm)
        .arg("-o")
        .arg(&obj)
        .status()
        .map_err(|error| format!("could not start NASM: {error}"))?;

    if !assembled.success() {
        return Err("NASM failed to assemble the program".into());
    }

    let linked = Command::new(linker)
        .arg("/entry:mainCRTStartup")
        .arg("/subsystem:console")
        .arg("/nodefaultlib")
        .arg(format!("/out:{}", exe.display()))
        .arg(&obj)
        .arg("kernel32.lib")
        .status()
        .map_err(|error| format!("could not start linker: {error}"))?;

    if !linked.success() {
        return Err(
            "linking failed. Check that Windows SDK libraries are available.".into(),
        );
    }

    let _ = fs::remove_file(&obj);

    println!("Executable generated: {}", exe.display());

    Ok(())
}

fn source_argument(args: &[String]) -> Result<&Path, String> {
    let filename = args
        .get(1)
        .ok_or("missing source file. Run 'zuno help'.")?;

    Ok(Path::new(filename))
}

fn build(source_path: &Path) -> Result<PathBuf, String> {
    let source = read_source(source_path)?;
    let (_, ir) = compile_to_ir(&source)?;

    let (asm, exe) = output_paths(source_path)?;

    emit_assembly(&ir, &asm)?;

    println!("Zuno: {}", source_path.display());
    println!("Assembly generated: {}", asm.display());

    native_build(&asm, &exe)?;

    Ok(exe)
}

fn inspect(args: &[String]) -> Result<(), String> {
    let path = source_argument(args)?;

    let stage_index = args
        .iter()
        .position(|arg| arg == "--stage")
        .ok_or("missing --stage ast|ir")?;

    let stage = args
        .get(stage_index + 1)
        .ok_or("missing inspection stage")?;

    let source = read_source(path)?;
    let tokens = Lexer::new(&source).tokenize();
    let ast = Parser::new(tokens).parse_program();

    match stage.as_str() {
        "ast" => {
            println!("ZUNO ABSTRACT SYNTAX TREE\n");
            println!("{ast:#?}");
        }

        "ir" => {
            let ir = IRGenerator::new().generate_program(ast);

            println!("ZUNO INTERMEDIATE REPRESENTATION\n");
            println!("{ir:#?}");
        }

        _ => {
            return Err(format!(
                "unknown stage '{stage}'. Supported stages: ast, ir"
            ));
        }
    }

    Ok(())
}

fn execute(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        None | Some("help" | "--help" | "-h") => {
            help();
            Ok(())
        }

        Some("--version" | "-V") => {
            println!("zuno {VERSION}");
            Ok(())
        }

        Some("build") => {
            build(source_argument(args)?)?;
            Ok(())
        }

        Some("run") => {
            let exe = build(source_argument(args)?)?;

            println!("\nRunning Zuno program...\n");

            let status = Command::new(&exe)
                .status()
                .map_err(|error| format!("could not execute program: {error}"))?;

            if !status.success() {
                return Err(format!("program exited with status: {status}"));
            }

            Ok(())
        }

        Some("check") => {
            let path = source_argument(args)?;
            let source = read_source(path)?;

            compile_to_ir(&source)?;

            println!("OK: {} contains no compilation errors", path.display());

            Ok(())
        }

        Some("inspect") => inspect(args),

        Some("clean") => {
            let build_dir = Path::new("build");

            if build_dir.exists() {
                fs::remove_dir_all(build_dir)
                    .map_err(|error| format!("clean failed: {error}"))?;
            }

            println!("Build artifacts removed.");

            Ok(())
        }

        Some(command) => Err(format!(
            "unknown command '{command}'. Run 'zuno help'."
        )),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    std::panic::set_hook(Box::new(|_| {}));

    match std::panic::catch_unwind(|| execute(&args)) {
        Ok(Ok(())) => ExitCode::SUCCESS,

        Ok(Err(error)) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }

        Err(_) => {
            eprintln!("error: compiler failed while processing source");
            ExitCode::FAILURE
        }
    }
}
