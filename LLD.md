# Low-Level Design (LLD) - implot

## 1. Module Structure

The project will follow the module hierarchy defined in HLD section 5:

- `src/main.rs`: Entry point, initializes `AppState` and starts the REPL.
- `src/repl.rs`: REPL loop implementation using `rustyline`.
- `src/history.rs`: History persistence and management.
- `src/parser.rs`: Command parsing (raw Gnuplot vs. Special).
- `src/error.rs`: Custom error types using `thiserror`.
- `src/templates/mod.rs`: Template registry and management.
- `src/templates/substitution.rs`: Template parameter substitution logic.
- `src/gnuplot/mod.rs`: Gnuplot interface.
- `src/gnuplot/process.rs`: Gnuplot process lifecycle and communication management.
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
```

## 3. Component Details

### 3.1 Parser (`parser.rs`)
- Parses user input to distinguish between Gnuplot commands and special TUI commands.
- Special commands are prefixed with `:`.

### 3.2 Gnuplot Interface (`src/gnuplot/`)
- `process.rs`: Manages the `gnuplot` child process using `std::process::Command`.
- Uses buffered pipes for communication (stdin/stderr).

### 3.3 Template Substitution (`src/templates/substitution.rs`)
- Handles replacing `{{key}}` placeholders in template scripts.

### 3.4 Config & History
- Uses `serde` and `toml` for configuration.
- `dirs` crate for cross-platform path resolution (e.g., `~` expansion).
- `HistoryManager` handles persistent command history.

## 4. Error Handling
- Custom `ImplotError` enum with `thiserror`.
- Result type: `pub type Result<T> = std::result::Result<T, ImplotError>;`.
