# Low-Level Design (LLD) - implot

## 1. Module Structure

The project will follow the module hierarchy defined in HLD section 5:

- `src/main.rs`: Entry point, initializes `AppState` and starts the REPL.
- `src/repl.rs`: REPL loop implementation using `rustyline`.
- `src/history.rs`: History persistence and management.
- `src/formatter.rs`: Output formatting and coloring.
- `src/parser.rs`: Command parsing (raw Gnuplot vs. Special).
- `src/executor.rs`: Routing and executing commands.
- `src/commands/mod.rs`: Special command handlers.
- `src/completion.rs`: Fuzzy completion engine.
- `src/templates/mod.rs`: Template registry and management.
- `src/templates/substitution.rs`: Template parameter substitution logic.
- `src/gnuplot/mod.rs`: Gnuplot interface.
- `src/gnuplot/process.rs`: Gnuplot process lifecycle management.
- `src/gnuplot/comm.rs`: IPC communication with Gnuplot stdin/stdout/stderr.
- `src/config.rs`: Configuration management.

## 2. Data Structures

### 2.1 Command Enums (from HLD 3.1)

```rust
pub enum Command {
    Gnuplot(String),
    Special(SpecialCommand),
}

pub enum SpecialCommand {
    Help(Option<String>),
    Template(TemplateOp),
    Export { format: String, path: String },
    Preview { toggle: bool },
    Load { path: String },
    Save { path: String },
    Clear,
    History { pattern: Option<String> },
    Quit,
}

pub enum TemplateOp {
    List,
    Load(String),
}
```

### 2.2 Configuration and State (from HLD 3.1 & 3.2)

```rust
pub struct Config {
    pub gnuplot_path: String,
    pub editor_mode: EditorMode,
    pub theme: ThemeConfig,
    pub history_size: usize,
    pub auto_save: bool,
    pub preview_enabled: bool,
    pub custom_templates_dir: String,
}

pub enum EditorMode {
    Emacs,
    Vi,
}

pub enum ThemeConfig {
    Auto,
    Light,
    Dark,
}

pub struct AppState {
    pub repl: ReplState,
    pub gnuplot: GnuplotState,
    pub config: Config,
    pub templates: TemplateRegistry,
}

pub struct TemplateRegistry {
    pub templates: Vec<Template>,
}
```

## 3. Component Details

### 3.1 Parser (`parser.rs`)
- Uses `regex` to detect if a line starts with `:`.
- If it starts with `:`, parses it into a `SpecialCommand`.
- Otherwise, returns `Command::Gnuplot`.

### 3.2 Gnuplot Interface (`src/gnuplot/`)
- `process.rs`: Uses `std::process::Command` to spawn `gnuplot`.
- `comm.rs`: Uses `std::io::Write` for stdin and `std::io::BufRead` for stdout/stderr.

### 3.3 Template Substitution (`src/templates/substitution.rs`)
- Function `substitute(script: &str, params: &HashMap<String, String>) -> String`.
- Replaces `{{key}}` with corresponding value from the map.

### 3.4 Config & History
- Use `serde` with `derive(Serialize, Deserialize)`.
- `toml` crate for configuration files.
- History stored as a plain text file.

## 4. Error Handling
- Use a custom `Error` enum with `thiserror`.
- Result type: `type Result<T> = std::result::Result<T, implot::Error>;`.
