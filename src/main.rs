use clap::{Parser, Subcommand, ValueEnum};
use rewrite_in_rust as rir;
use std::{io::Write, path::PathBuf};
#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Emit a versioned JSON document; errors are JSON on stderr.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// List stages, prerequisites and conditional practice skills.
    Tree,
    /// Print a bundled SKILL.md by its exact name.
    Skill { name: String },
    /// Read a source-language, Rust practice, or crate-alternatives guide.
    Guide {
        #[arg(value_enum)]
        topic: Guide,
    },
    /// Initialize a separate migration kit; does not translate or execute source.
    Init {
        #[arg(long)]
        source: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, value_enum)]
        from: Language,
    },
    /// Validate bundled skill graph and local reference links, not migration parity.
    Validate,
}
#[derive(Clone, Copy, ValueEnum)]
enum Language {
    Python,
    Javascript,
    Go,
    Cpp,
    Managed,
    Shell,
    Ruby,
}
impl Language {
    fn name(self) -> &'static str {
        match self {
            Self::Python => "python",
            Self::Javascript => "javascript",
            Self::Go => "go",
            Self::Cpp => "cpp",
            Self::Managed => "managed",
            Self::Shell => "shell",
            Self::Ruby => "ruby",
        }
    }
}
#[derive(Clone, Copy, ValueEnum)]
enum Guide {
    Python,
    Javascript,
    Go,
    Cpp,
    Managed,
    Shell,
    Ruby,
    Tools,
    Rust,
    LibraryApi,
    Ownership,
    Errors,
    Concurrency,
    Dependencies,
    Ffi,
    Testing,
    Performance,
}
fn json(kind: &str, data: impl serde::Serialize) -> Result<(), Box<dyn std::error::Error>> {
    let mut out = std::io::stdout().lock();
    serde_json::to_writer(
        &mut out,
        &serde_json::json!({"schema_version":1,"kind":kind,"data":data}),
    )?;
    writeln!(out)?;
    Ok(())
}
fn run(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    match &args.command {
        Command::Tree => {
            let catalog = rir::catalog()?;
            if args.json {
                json("tree", catalog)?;
            } else {
                for node in catalog.skills {
                    println!(
                        "{} [{}]{}",
                        node.name,
                        node.kind,
                        if node.requires.is_empty() {
                            String::new()
                        } else {
                            format!(" <- {}", node.requires.join(", "))
                        }
                    );
                }
            }
        }
        Command::Skill { name } => {
            let content = rir::content(&format!("skills/{name}/SKILL.md"))?;
            if args.json {
                json("skill", serde_json::json!({"name":name,"content":content}))?;
            } else {
                print!("{content}");
            }
        }
        Command::Guide { topic } => {
            let file = match topic {
                Guide::Python => "languages/python",
                Guide::Javascript => "languages/javascript",
                Guide::Go => "languages/go",
                Guide::Cpp => "languages/cpp",
                Guide::Managed => "languages/managed",
                Guide::Shell => "languages/shell",
                Guide::Ruby => "languages/ruby",
                Guide::Tools => "tool-alternatives",
                Guide::Rust => "rust/index",
                Guide::LibraryApi => "rust/library-api",
                Guide::Ownership => "rust/ownership",
                Guide::Errors => "rust/errors",
                Guide::Concurrency => "rust/concurrency",
                Guide::Dependencies => "rust/dependencies",
                Guide::Ffi => "rust/ffi",
                Guide::Testing => "rust/testing",
                Guide::Performance => "rust/performance",
            };
            let content = rir::content(&format!("guides/{file}.md"))?;
            if args.json {
                json("guide", serde_json::json!({"content":content}))?;
            } else {
                print!("{content}");
            }
        }
        Command::Init {
            source,
            output,
            from,
        } => {
            let result = rir::initialize(source, output, from.name())?;
            if args.json {
                json("initialized", result)?;
            } else {
                println!(
                    "Migration workspace initialized. No source was executed or converted.\nOpen its AGENTS.md with your coding agent to begin analysis."
                );
            }
        }
        Command::Validate => {
            let count = rir::validate()?;
            if args.json {
                json(
                    "validation",
                    serde_json::json!({"skills":count,"valid":true,"scope":"bundle_structure"}),
                )?;
            } else {
                println!(
                    "Validated {count} skills and their local links. This does not prove migration correctness."
                );
            }
        }
    }
    Ok(())
}
fn main() -> std::process::ExitCode {
    let args = Args::parse();
    match run(&args) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            if args.json {
                eprintln!(
                    "{}",
                    serde_json::json!({"schema_version":1,"kind":"error","error":{"message":error.to_string()}})
                );
            } else {
                eprintln!("rewrite-in-rust: {error}");
            }
            std::process::ExitCode::FAILURE
        }
    }
}
