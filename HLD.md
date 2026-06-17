# High-Level Design (HLD)
## implot: Modern TUI Wrapper for Gnuplot

### 1. Architecture Overview

implot follows a modular, layered architecture designed for maintainability, extensibility, and performance. The system is organized into distinct layers with clear separation of concerns.

```
┌─────────────────────────────────────────────────────────────┐
│                      User Interface Layer                    │
│                   (Readline REPL Interface)                  │
└──────────────────────┬──────────────────────────────────────┘
                       │
┌──────────────────────▼──────────────────────────────────────┐
│                    Command Layer                             │
│         (Parser, Executor, Special Commands)                │
└──────────────────────┬──────────────────────────────────────┘
                       │
┌──────────────────────▼──────────────────────────────────────┐
│                  Feature Modules                             │
│    ┌──────────────┬──────────────┬──────────────┐            │
│    │  Completion  │  Templates   │  Preview     │            │
│    ├──────────────┼──────────────┼──────────────┤            │
│    │  History     │  Config      │  Export      │            │
│    └──────────────┴──────────────┴──────────────┘            │
└──────────────────────┬──────────────────────────────────────┘
                       │
┌──────────────────────▼──────────────────────────────────────┐
│                  Gnuplot Interface                           │
│         (Process Management, IPC, Communication)            │
└──────────────────────┬──────────────────────────────────────┘
                       │
┌──────────────────────▼──────────────────────────────────────┐
│                Gnuplot Backend                               │
│             (External Process - Not Managed)                │
└─────────────────────────────────────────────────────────────┘
```

### 2. Core Components

#### 2.1 User Interface Layer (UI)
**Responsibility:** Handle user input/output and readline interaction

**Sub-components:**
- **REPL Engine** (`repl.rs`)
  - Uses `rustyline` crate for readline functionality
  - Manages command input prompt and display
  - Handles keybindings (Ctrl+A, Ctrl+E, Ctrl+R, etc.)
  - Supports Emacs and Vi editing modes
  - Executes user input through command parser

- **History Manager** (`history.rs`)
  - Persist command history to disk (~/.config/implot/history)
  - Load history on startup
  - Manage history size limits
  - Support reverse search (Ctrl+R)

- **Output Formatter** (`formatter.rs`)
  - Format command output for display
  - Color/syntax highlighting for errors vs. success
  - Format status messages and feedback
  - Handle special character display (unicode support)

#### 2.2 Command Layer (Core Logic)
**Responsibility:** Parse and route commands appropriately

**Sub-components:**
- **Command Parser** (`parser.rs`)
  - Distinguish between Gnuplot commands and special commands (`:`)
  - Parse special command syntax (`:command [args]`)
  - Validate command structure
  - Extract parameters and options

- **Command Executor** (`executor.rs`)
  - Route special commands to appropriate handlers
  - Send Gnuplot commands to Gnuplot backend
  - Handle command results and error responses
  - Maintain execution context (variables, state)

- **Special Command Handlers** (`commands/`)
  - `:help` - Display help for commands
  - `:template` - Load and manage templates
  - `:export` - Export plots in various formats
  - `:preview` - Toggle preview window
  - `:load` / `:save` - File operations
  - `:clear` - Clear terminal
  - `:history` - Display/search history
  - `:quit` / `:exit` - Clean shutdown

#### 2.3 Feature Modules

**Completion Module** (`completion.rs`)
- Implement fuzzy matching algorithm
- Maintain command/function database
- Generate completion suggestions ranked by relevance
- Provide quick help/documentation for suggestions
- Integration with rustyline for Tab completion

**Templates Module** (`templates/`)
- Load templates from disk/embedded resources
- Template directory structure and discovery
- Template instantiation with parameter substitution
- Template browser functionality
- Template validation

**Preview Module** (`preview.rs`)
- Spawn/manage preview window process
- IPC communication with preview process
- Handle plot rendering via Gnuplot
- Terminal detection and configuration
- Support for multiple preview backends (optional)

**Configuration Module** (`config.rs`)
- Parse TOML/YAML configuration files
- Load defaults from ~/.config/implot/config.toml
- Support environment variable overrides
- Configuration schema and validation
- Hot-reload capability (optional)

**Export Module** (`export.rs`)
- Coordinate with Gnuplot for plot export
- Support multiple output formats (PNG, SVG, PDF, ASCII)
- Handle file I/O and error checking
- Provide progress feedback

#### 2.4 Gnuplot Interface Layer
**Responsibility:** Manage interaction with external Gnuplot process

**Sub-components:**
- **Process Manager** (`gnuplot/process.rs`)
  - Spawn Gnuplot process on startup
  - Detect and validate Gnuplot installation
  - Handle process termination and cleanup
  - Restart on failure

- **Communication Handler** (`gnuplot/comm.rs`)
  - Send commands to Gnuplot via stdin
  - Read Gnuplot output from stdout
  - Capture and parse error messages from stderr
  - Non-blocking I/O for responsiveness
  - Timeout handling for long-running operations

- **Response Parser** (`gnuplot/parser.rs`)
  - Parse Gnuplot output/responses
  - Detect success vs. error conditions
  - Extract relevant data from responses
  - Handle version-specific differences

- **Error Handler** (`gnuplot/error.rs`)
  - Convert Gnuplot errors to user-friendly messages
  - Provide context and suggestions for common errors
  - Log errors for debugging

### 3. Data Structures

#### 3.1 Core Data Types
```rust
// Command representation
pub enum Command {
    Gnuplot(String),                    // Raw Gnuplot command
    Special(SpecialCommand),            // Special command (starts with :)
}

pub enum SpecialCommand {
    Help(Option<String>),               // :help [topic]
    Template(TemplateOp),               // :template operations
    Export { format: String, path: String },
    Preview { toggle: bool },
    Load { path: String },
    Save { path: String },
    Clear,
    History { pattern: Option<String> },
    Quit,
}

// Execution result
pub struct CommandResult {
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
    pub took_ms: u64,
}

// Template structure
pub struct Template {
    pub name: String,
    pub description: String,
    pub category: String,
    pub script: String,
    pub parameters: Vec<Parameter>,
    pub preview_image: Option<Vec<u8>>,
}

pub struct Parameter {
    pub name: String,
    pub default: String,
    pub description: String,
}

// Configuration structure
pub struct Config {
    pub gnuplot_path: String,
    pub editor_mode: EditorMode,        // Emacs or Vi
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
```

#### 3.2 State Management
```rust
pub struct AppState {
    pub repl: ReplState,
    pub gnuplot: GnuplotState,
    pub config: Config,
    pub templates: TemplateRegistry,
}

pub struct ReplState {
    pub current_script: String,
    pub history: Vec<String>,
    pub last_result: Option<CommandResult>,
}

pub struct GnuplotState {
    pub process: Option<Child>,
    pub version: String,
    pub terminal_type: String,
    pub variables: HashMap<String, String>,
}
```

### 4. Data Flow

#### 4.1 Command Execution Flow
```
User Input
    │
    ├─→ Readline Parser (rustyline)
    │
    ├─→ Command Parser (parser.rs)
    │   ├─→ If starts with ':'
    │   │   └─→ Special Command Handler
    │   │       ├─→ Template, Export, Preview, etc.
    │   │       └─→ Return result to formatter
    │   │
    │   └─→ If Gnuplot command
    │       └─→ Gnuplot Handler
    │
    ├─→ Output Formatter (formatter.rs)
    │
    └─→ Display + Add to History
```

#### 4.2 Tab Completion Flow
```
User presses Tab
    │
    ├─→ rustyline triggers completion callback
    │
    ├─→ Completion Engine (completion.rs)
    │   ├─→ Extract partial word from input
    │   ├─→ Load command/function database
    │   ├─→ Fuzzy match against database
    │   ├─→ Rank results by relevance
    │   └─→ Return top N suggestions
    │
    └─→ Display suggestions + allow selection
```

#### 4.3 Preview Window Flow
```
:preview command or Ctrl+P
    │
    ├─→ Toggle preview state
    │
    ├─→ If enabled:
    │   ├─→ Spawn preview process
    │   ├─→ Send current plot to Gnuplot
    │   ├─→ Render output in preview window
    │   └─→ Listen for updates from REPL
    │
    └─→ If disabled:
        └─→ Close preview window process
```

#### 4.4 Gnuplot Communication Flow
```
Command to Gnuplot
    │
    ├─→ Communication Handler (gnuplot/comm.rs)
    │   ├─→ Acquire process stdin/stdout locks
    │   ├─→ Send command + newline
    │   ├─→ Set timeout (e.g., 5 seconds)
    │   └─→ Non-blocking read of response
    │
    ├─→ Response Parser (gnuplot/parser.rs)
    │   ├─→ Parse output
    │   ├─→ Detect errors
    │   └─→ Extract data if applicable
    │
    └─→ Return CommandResult to executor
```

### 5. Module Dependencies

```
main.rs
    ├─→ repl.rs (REPL engine)
    │   ├─→ history.rs (history manager)
    │   ├─→ parser.rs (command parser)
    │   ├─→ executor.rs (command executor)
    │   ├─→ formatter.rs (output formatter)
    │   ├─→ completion.rs (tab completion)
    │   └─→ config.rs (configuration)
    │
    ├─→ commands/ (special command handlers)
    │   ├─→ help.rs
    │   ├─→ template.rs
    │   ├─→ export.rs
    │   ├─→ preview.rs
    │   ├─→ load_save.rs
    │   └─→ ...
    │
    ├─→ gnuplot/ (Gnuplot interface)
    │   ├─→ process.rs (process management)
    │   ├─→ comm.rs (communication)
    │   ├─→ parser.rs (response parsing)
    │   └─→ error.rs (error handling)
    │
    ├─→ templates/ (template system)
    │   ├─→ registry.rs (template management)
    │   ├─→ loader.rs (file loading)
    │   └─→ substitution.rs (parameter substitution)
    │
    └─→ config.rs (configuration management)
```

### 6. Concurrency Model

- **Main REPL thread:** Handles user input and coordinates operations
- **Gnuplot process:** Runs as separate spawned child process with stdin/stdout
- **Preview window (optional):** Separate process or rendering thread
- **History manager:** Lazy disk I/O in background (non-blocking)

**Synchronization:**
- Use channels for inter-thread communication if needed
- Mutex guards for shared state (AppState)
- Non-blocking I/O for Gnuplot communication

### 7. Error Handling Strategy

**Error Layers:**
1. **User Input Errors:** Caught by parser, provide helpful suggestions
2. **Gnuplot Errors:** Parsed and translated to user-friendly messages
3. **File I/O Errors:** Clear messages for file not found, permission denied, etc.
4. **System Errors:** Graceful degradation with informative logs

**Error Propagation:**
- Use Result types throughout
- Convert to user-facing error messages at UI layer
- Log all errors for debugging

### 8. Configuration Architecture

**Configuration Hierarchy (highest priority first):**
1. Command-line arguments (when implemented)
2. Environment variables
3. User config file (~/.config/implot/config.toml)
4. Built-in defaults

**Example config.toml:**
```toml
[editor]
mode = "emacs"  # or "vi"
history_size = 1000

[display]
theme = "auto"  # auto, light, dark

[gnuplot]
path = "gnuplot"
timeout_seconds = 5

[preview]
enabled = true
width = 80
height = 24

[paths]
custom_templates = "~/.config/implot/templates"
```

### 9. Extension Points

**Future extensibility:**
- Plugin system for custom commands (`:plugin load <name>`)
- Custom completion providers
- Template sources (remote repositories)
- Multiple Gnuplot backends or alternatives
- Output destination handlers (file, clipboard, network)

### 10. Performance Considerations

- **Lazy loading:** Templates and documentation loaded on-demand
- **Caching:** Completion suggestions cached with invalidation strategy
- **Non-blocking I/O:** All Gnuplot communication non-blocking
- **Memory efficiency:** Stream large data files rather than loading entirely
- **History optimization:** Limit in-memory history, disk persistence handles overflow

### 11. Testing Strategy

**Unit Tests:**
- Parser tests for command validation
- Fuzzy matching algorithm tests
- Template substitution tests
- Configuration parsing tests

**Integration Tests:**
- REPL command execution flows
- Gnuplot integration with mock process
- File I/O operations

**System Tests:**
- End-to-end workflows
- Cross-platform compatibility (Linux, macOS, Windows)
- Long-running stability tests

### 12. Deployment & Distribution

- **Binary distribution:** Standalone executable
- **Package managers:** Cargo/crates.io, Homebrew, APT, etc.
- **Platform-specific:** Detect OS and optimize accordingly
- **Embedded resources:** Templates and defaults compiled into binary

---

**Status:** Draft  
**Last Updated:** 2026-06-17  
**Version:** 1.0
